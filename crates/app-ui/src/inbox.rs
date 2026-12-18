//! The Inbox page: today's greeting, Needs attention, the sections enabled
//! plugins add, and Recent. `app-core` builds what it shows; this draws it
//! and follows the links you choose.

use std::time::Duration;

use app_core::{App, FileLink, Inbox, InboxSection, OpenAs, ViewKind};
use egui::{
    Align, Id, Label, Layout, Rect, Response, RichText, Sense, Stroke, Ui, UiBuilder,
    accesskit::Role, pos2, vec2,
};

use crate::theme::{
    HAIRLINE, SPACE_4, SPACE_8, SPACE_12, SPACE_16, SPACE_24, card_frame, card_radius,
    control_radius, control_sm_radius, margin_xy,
};
use crate::{
    common::{NodeBounds, mix, section_card},
    icons,
    plugin_view::{self, Pass},
    theme::{BODY_SIZE, LARGE_TITLE_SIZE, Palette, SUPPORTING_SIZE, Weight, text as themed_text},
};

/// The size of the greeting at the top.
const GREETING_SIZE: f32 = LARGE_TITLE_SIZE;
/// The widest the Inbox's column grows, padding included.
const COLUMN_WIDTH: f32 = 672.0 - 48.0;
/// The space between the Inbox's parts.
const GAP: f32 = SPACE_24;

/// A link you chose, and how to open what it names.
enum Follow {
    Link(FileLink, OpenAs),
    Note(String, OpenAs),
}

/// The Inbox, with the plugins' sections as `pass` shows them.
pub(crate) fn show(ui: &mut Ui, app: &mut App, pass: Pass) {
    let window = pass.window;
    let inbox = app.inbox(pass.frame);
    // The greeting changes with the hour.
    ui.ctx().request_repaint_after(Duration::from_secs(60));
    let available = ui.available_rect_before_wrap();
    let width = available.width().min(COLUMN_WIDTH);
    let column = Rect::from_min_size(
        pos2(available.center().x - width / 2.0, available.top()),
        vec2(width, available.height()),
    );
    let builder = UiBuilder::new()
        .max_rect(column)
        .layout(Layout::top_down(Align::Min));
    let follow = ui
        .bounded_scope(builder, |ui| page(ui, app, window, &inbox))
        .inner;
    match follow {
        Some(Follow::Link(link, how)) => app.follow_link(&link, how),
        Some(Follow::Note(path, how)) => app.open_file(&path, how),
        None => {}
    }
}

fn page(ui: &mut Ui, app: &mut App, window: Id, inbox: &Inbox) -> Option<Follow> {
    let mut follow = None;
    heading(ui, inbox.greeting, 0, GREETING_SIZE);
    ui.add_space(SPACE_4);
    if !inbox.waiting.is_empty() {
        ui.add_space(GAP);
        crate::waiting::list(ui, app);
    }
    if !inbox.needs_attention.is_empty() {
        ui.add_space(GAP);
        follow = follow.or(needs_attention(ui, inbox));
    }
    for section in &inbox.sections {
        ui.add_space(GAP);
        plugin_section(ui, app, window, section);
    }
    ui.add_space(GAP);
    follow.or(recent(ui, inbox))
}

/// Draw `text` as a heading at `level`, counted from 0 for the page's own.
fn heading(ui: &mut Ui, text: &str, level: usize, size: f32) {
    let weight = if level == 0 {
        Weight::Semibold
    } else {
        Weight::Medium
    };
    let response = ui.label(themed_text(ui.ctx(), text, size, weight));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(Role::Heading);
        node.set_level(level);
        node.clear_value();
        node.set_label(text);
    });
}

/// A section heading in the Inbox, shared with plugin sections.
fn section_heading(ui: &mut Ui, text: &str, icon: icons::Icon) {
    plugin_view::section_header_with_icon(ui, text, None, None, Some(icon));
}

/// A bordered box that holds a part's rows.
fn rows<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame(ui.ctx())
        .inner_margin(margin_xy(SPACE_16, SPACE_12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// How a click on a link opens what it names, as a click in the file tree
/// does: a preview, or a kept tab with Cmd-click (Ctrl-click on Windows
/// and Linux) or a middle-click. A double-click can't keep the tab here as
/// it does in the tree: the first click's preview takes the Inbox's place,
/// so the second lands on the note.
fn opened_as(ui: &Ui, response: &Response) -> Option<OpenAs> {
    if response.middle_clicked() {
        Some(OpenAs::Kept)
    } else if response.clicked() {
        let command = ui.input(|input| input.modifiers.command);
        Some(if command {
            OpenAs::Kept
        } else {
            OpenAs::Preview
        })
    } else {
        None
    }
}

fn needs_attention(ui: &mut Ui, inbox: &Inbox) -> Option<Follow> {
    let palette = Palette::of(ui.ctx());
    let mut follow = None;
    section_heading(ui, "Needs attention", icons::WARNING);
    ui.add_space(SPACE_8);
    let list = UiBuilder::new()
        .accessibility_role(Role::List)
        .accessibility_label("Needs attention");
    ui.bounded_scope(list, |ui| {
        rows(ui, |ui| {
            for (index, item) in inbox.needs_attention.iter().enumerate() {
                if index > 0 {
                    ui.separator();
                }
                let row = UiBuilder::new()
                    .accessibility_role(Role::ListItem)
                    .accessibility_label(item.message.clone());
                ui.bounded_scope(row, |ui| {
                    ui.add(Label::new(RichText::new(&item.message).size(BODY_SIZE)).wrap());
                    ui.horizontal_wrapped(|ui| {
                        for link in &item.links {
                            let response = attention_link(ui, &link.label, &palette);
                            if let Some(how) = opened_as(ui, &response) {
                                follow = Some(Follow::Link(link.clone(), how));
                            }
                        }
                    });
                });
            }
        });
    });
    follow
}

/// A plugin's section: the view it drew, or why it couldn't load or draw,
/// in its own place. What you do there goes back to the plugin.
fn plugin_section(ui: &mut Ui, app: &mut App, window: Id, section: &InboxSection) {
    // A section that draws its own heading, with its icon and buttons,
    // gets no other.
    let own_heading = section.content.as_ref().as_ref().is_ok_and(|view| {
        view.root()
            .children
            .iter()
            .any(|child| matches!(child.kind, ViewKind::Heading { .. }))
    });
    if !own_heading {
        let icon = icons::of_kind(app_core::PageKind::of_plugin(&section.plugin_id))
            .unwrap_or(icons::PUZZLE_PIECE);
        section_heading(ui, &section.title, icon);
        ui.add_space(SPACE_8);
    }
    let empty = section
        .content
        .as_ref()
        .as_ref()
        .is_ok_and(|view| view.root().children.is_empty());
    if empty {
        return;
    }
    let place = (section.plugin_id.as_str(), section.section_id.as_str());
    plugin_view::show_section(ui, app, window, place, &section.content);
}

/// A link inside Needs attention with hover, pointer-down and focus feedback.
fn attention_link(ui: &mut Ui, label: &str, palette: &Palette) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(SUPPORTING_SIZE),
        egui::Color32::PLACEHOLDER,
    );
    let (rect, response) = ui.allocate_exact_size(galley.size(), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(Role::Link, true, label));
    if ui.is_rect_visible(rect) {
        let pressed = response.is_pointer_button_down_on();
        let hovered = response.hovered();
        let color = if pressed {
            palette.foreground.gamma_multiply(0.75)
        } else if hovered {
            palette.foreground
        } else {
            palette.muted_foreground
        };
        ui.painter().galley(rect.min, galley, color);
        if hovered || pressed {
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(HAIRLINE, color));
        }
        if response.has_focus() {
            crate::common::focus_ring(ui.painter(), rect.expand(2.0), control_sm_radius(), palette);
        }
    }
    response
}

fn recent(ui: &mut Ui, inbox: &Inbox) -> Option<Follow> {
    section_heading(ui, "Recent", icons::NEW_NOTE);
    ui.add_space(SPACE_8);
    if inbox.recent.is_empty() {
        rows(ui, |ui| {
            let palette = Palette::of(ui.ctx());
            ui.spacing_mut().item_spacing.y = SPACE_4;
            ui.label(
                RichText::new("No notes yet.")
                    .size(BODY_SIZE)
                    .color(palette.foreground),
            );
            ui.label(
                RichText::new("Create a note from the sidebar.")
                    .size(SUPPORTING_SIZE)
                    .color(palette.muted_foreground),
            );
        });
        return None;
    }
    let palette = Palette::of(ui.ctx());
    let mut follow = None;
    // Elevated card of 40 px rows with hairline dividers between,
    // each filling on hover and pointer-down.
    section_card(ui.ctx()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        let count = inbox.recent.len();
        let inner_r = card_radius().nw.saturating_sub(1);
        for (index, note) in inbox.recent.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
            // Notes that share a title show their paths to tell them
            // apart.
            let label = if note.shares_title {
                format!("{}, {}", note.title, note.relative_path)
            } else {
                note.title.clone()
            };
            response.widget_info(|| egui::WidgetInfo::labeled(Role::Link, true, &label));
            let path = note.relative_path.clone();
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_description(path);
            });
            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                if response.is_pointer_button_down_on() || response.hovered() {
                    let corner = egui::CornerRadius {
                        nw: if index == 0 { inner_r } else { 0 },
                        ne: if index == 0 { inner_r } else { 0 },
                        sw: if index + 1 == count { inner_r } else { 0 },
                        se: if index + 1 == count { inner_r } else { 0 },
                    };
                    let fill_rect = Rect::from_min_max(
                        pos2(
                            rect.left() + HAIRLINE,
                            if index == 0 {
                                rect.top() + HAIRLINE
                            } else {
                                rect.top()
                            },
                        ),
                        pos2(
                            rect.right() - HAIRLINE,
                            if index + 1 == count {
                                rect.bottom() - HAIRLINE
                            } else {
                                rect.bottom()
                            },
                        ),
                    );
                    let fill = if response.is_pointer_button_down_on() {
                        mix(palette.accent, palette.foreground, 0.05)
                    } else {
                        palette.accent
                    };
                    painter.rect_filled(fill_rect, corner, fill);
                }
                if index > 0 {
                    painter.hline(
                        (rect.left() + HAIRLINE)..=(rect.right() - HAIRLINE),
                        rect.top(),
                        Stroke::new(HAIRLINE, palette.border.gamma_multiply(0.6)),
                    );
                }
                let room = (rect.width() - 32.0).max(0.0);
                let title_room = if note.shares_title { room * 0.65 } else { room };
                let title = egui::WidgetText::from(
                    RichText::new(&note.title).font(egui::FontId::proportional(BODY_SIZE)),
                )
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Truncate),
                    title_room,
                    egui::TextStyle::Body,
                );
                let at = pos2(rect.left() + 16.0, rect.center().y - title.size().y / 2.0);
                let end = at.x + title.size().x;
                painter.galley(at, title, palette.foreground);
                if note.shares_title {
                    let path_room = (rect.right() - 16.0 - end - 8.0).max(0.0);
                    if path_room > 0.0 {
                        let path = egui::WidgetText::from(
                            RichText::new(&note.relative_path)
                                .font(egui::FontId::proportional(SUPPORTING_SIZE)),
                        )
                        .into_galley(
                            ui,
                            Some(egui::TextWrapMode::Truncate),
                            path_room,
                            egui::TextStyle::Small,
                        );
                        let at = pos2(end + 8.0, rect.center().y - path.size().y / 2.0);
                        let shown = Rect::from_min_size(at, path.size());
                        painter.galley(at, path, palette.muted_foreground);
                        // The path reads on its own too, as the legacy
                        // label beside the title did.
                        let label = ui.interact(shown, response.id.with("path"), Sense::hover());
                        let text = note.relative_path.clone();
                        label.widget_info(|| egui::WidgetInfo::labeled(Role::Label, true, &text));
                    }
                }
                if response.has_focus() {
                    crate::common::focus_ring(
                        painter,
                        rect.shrink(2.0),
                        control_radius(),
                        &palette,
                    );
                }
            }
            let response = response.on_hover_text(&note.relative_path);
            if let Some(how) = opened_as(ui, &response) {
                follow = Some(Follow::Note(note.relative_path.clone(), how));
            }
        }
    });
    follow
}
