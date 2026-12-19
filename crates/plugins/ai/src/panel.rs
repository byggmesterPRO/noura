//! The Orb's side panel, which the pill with its name opens: its avatar
//! and name, the model it asks and how hard that model reasons, the
//! switches Noura draws for what it may do, then its recent runs, its
//! triggers in plain words, and Suggested. The default Orb has no file,
//! so its name stays; plain chats live in the sidebar under Chats.

use std::collections::HashSet;

use plugin_sdk::{
    EditableStyle, Event, GroupedPickerOption, PickerSection, Value, View,
    ai::{self, Effort, Model, Orb, OrbChanges, OrbStart, OrbState, Provider},
    clock,
};

use crate::{State, look, page, reason, triggers};

/// The node IDs events name.
const PANEL: &str = "orb-panel";
const NAME: &str = "orb-name";
const MODEL: &str = "orb-model";
const EFFORT: &str = "orb-effort";
const TRIGGERS: &str = "orb-triggers";
const ADD_TRIGGER: &str = "add-trigger";
const SHOW_ALL: &str = "orb-suggestions-more";
const START_SUGGESTION: &str = "suggestion-start:";
const HIDE_SUGGESTION: &str = "suggestion-hide:";
/// Opens Noura's sheet that approves what the Orb may do.
const REVIEW: &str = "orb-review";

/// The menu item that removes a trigger, followed by the trigger's index.
const REMOVE_TRIGGER: &str = "remove-trigger:";

/// How wide the panel is, in points.
const WIDTH: u32 = 320;

/// How many runs the panel lists.
const RUNS_SHOWN: u32 = 8;

/// How many models the model picker's Recent lists.
const RECENT_MODELS: usize = 5;

fn no_changes() -> OrbChanges {
    OrbChanges {
        title: None,
        instructions: None,
        avatar: None,
        color: None,
        provider: None,
        model: None,
        effort: None,
        tools: None,
        triggers: None,
    }
}

/// The model the Orb asks: its own when it names one, or its provider's,
/// as an entry of `models`, which gains it when Noura doesn't list it.
fn chosen_model(orb: &Orb, providers: &[Provider], models: &mut Vec<Model>) -> Option<Model> {
    let provider = look::provider_of(orb, providers)?;
    let id = orb.model.clone().unwrap_or_else(|| provider.model.clone());
    if let Some(known) = models
        .iter()
        .find(|model| model.provider == provider.id && model.id == id)
    {
        return Some(known.clone());
    }
    let named = Model {
        provider: provider.id,
        name: id.clone(),
        id,
        efforts: Vec::new(),
        default_effort: None,
    };
    models.push(named.clone());
    Some(named)
}

/// The models asked last, newest first, at most [`RECENT_MODELS`]: the
/// model of each chat's Orb, the chat changed last first, where a plain
/// chat's Orb is the default one. The chats and the Orbs already say it,
/// so the plugin keeps no list of its own.
fn recent_models<'a>(models: &'a [Model], providers: &[Provider]) -> Vec<&'a Model> {
    let orbs = ai::orbs().unwrap_or_default();
    let mut recent: Vec<&Model> = Vec::new();
    for chat in ai::chats().unwrap_or_default() {
        let id = chat.orb.as_deref().unwrap_or(look::DEFAULT_ORB);
        let Some(orb) = orbs.iter().find(|orb| orb.id == id) else {
            continue;
        };
        let Some(provider) = look::provider_of(orb, providers) else {
            continue;
        };
        let model = orb.model.as_deref().unwrap_or(&provider.model);
        let Some(model) = models
            .iter()
            .find(|known| known.provider == provider.id && known.id == model)
        else {
            continue;
        };
        if !recent.iter().any(|known| std::ptr::eq(*known, model)) {
            recent.push(model);
            if recent.len() == RECENT_MODELS {
                break;
            }
        }
    }
    recent
}

/// The model picker's sections: Recent, each model with its provider's
/// name after it, then one per provider, in the order Noura lists them.
fn model_sections(models: &[Model], providers: &[Provider]) -> Vec<PickerSection> {
    let provider_name = |id: &str| {
        providers
            .iter()
            .find(|provider| provider.id == id)
            .map(|provider| provider.name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or(id)
            .to_owned()
    };
    let option = |model: &Model, detail: Option<String>| {
        let label = Some(model.name.trim())
            .filter(|name| !name.is_empty())
            .unwrap_or(model.id.trim());
        (!label.is_empty()).then(|| GroupedPickerOption {
            id: look::model_id(&model.provider, &model.id),
            label: label.to_owned(),
            detail,
        })
    };
    let mut sections = Vec::new();
    let recent: Vec<GroupedPickerOption> = recent_models(models, providers)
        .into_iter()
        .filter_map(|model| option(model, Some(provider_name(&model.provider))))
        .collect();
    if !recent.is_empty() {
        sections.push(PickerSection {
            heading: "Recent".to_owned(),
            options: recent,
        });
    }
    for provider in providers {
        let mut ids = HashSet::new();
        let options: Vec<GroupedPickerOption> = models
            .iter()
            .filter(|model| model.provider == provider.id)
            .filter_map(|model| option(model, None))
            .filter(|option| ids.insert(option.id.clone()))
            .collect();
        if !options.is_empty() {
            sections.push(PickerSection {
                heading: provider_name(&provider.id),
                options,
            });
        }
    }
    sections
}

/// Draw the panel for `orb` as the view's last node.
pub(crate) fn draw(view: &mut View, state: &State, orb: &Orb) {
    let panel = view.side_panel(PANEL, &orb.title, WIDTH);
    view.large_avatar(panel, "orb-avatar", look::avatar(orb));
    let default = orb.id == look::DEFAULT_ORB;
    if default {
        view.section_heading(panel, NAME, &orb.title, None);
    } else {
        view.editable(panel, NAME, "Name", &orb.title, EditableStyle::Title, false);
    }
    if orb.state == OrbState::Review {
        if let Some(reason) = &orb.problem {
            view.text(panel, "orb-review-reason", reason);
        }
        view.button(panel, REVIEW, "Review");
    } else if let Some(problem) = &orb.problem {
        view.text(
            panel,
            "orb-problem",
            &format!("Noura can't run it: {problem}."),
        );
    }
    let providers = ai::providers().unwrap_or_default();
    let mut models = ai::models().unwrap_or_default();
    if let Some(chosen) = chosen_model(orb, &providers, &mut models) {
        let sections = model_sections(&models, &providers);
        let chosen_id = look::model_id(&chosen.provider, &chosen.id);
        let listed = sections
            .iter()
            .flat_map(|section| &section.options)
            .any(|option| option.id == chosen_id);
        if !sections.is_empty() {
            view.grouped_picker(
                panel,
                MODEL,
                "Model",
                "Search models",
                sections,
                listed.then_some(chosen_id.as_str()),
            );
        }
        if !chosen.efforts.is_empty() {
            let efforts: Vec<(&str, &str)> = chosen
                .efforts
                .iter()
                .map(|effort| (look::effort_id(*effort), look::effort_label(*effort)))
                .collect();
            let effort = orb
                .effort
                .filter(|effort| chosen.efforts.contains(effort))
                .or(chosen.default_effort);
            view.choice_input(
                panel,
                EFFORT,
                "Effort",
                &efforts,
                effort.map(look::effort_id),
            );
        }
    }
    // Noura draws Runs on, Ask before changes and Full access, and
    // answers them itself: only its own controls widen an Orb.
    view.orb_capabilities(panel, "orb-capabilities", &orb.id);
    if let Some(notice) = &state.panel_notice {
        view.text(panel, "panel-notice", notice);
    }
    if !default {
        draw_activity(view, panel, orb);
    }
    draw_suggestions(view, state, panel);
}

/// Suggestions from the workspace: up to three, or all after Show all,
/// each with Start and Hide.
fn draw_suggestions(view: &mut View, state: &State, panel: u32) {
    let Ok(home) = ai::home() else {
        return;
    };
    let all = if state.suggestion_open {
        ai::suggestions().unwrap_or_default()
    } else {
        home.suggested
    };
    if all.is_empty() {
        return;
    }
    let count = u32::try_from(all.len()).ok();
    let section = view.section(panel, "orb-suggested", "Suggested", count, None);
    for suggestion in &all {
        view.text(
            section,
            &format!("suggestion-title-{}", suggestion.id),
            &suggestion.title,
        );
        view.text(
            section,
            &format!("suggestion-reason-{}", suggestion.id),
            &suggestion.reason,
        );
        view.button(
            section,
            &format!("{START_SUGGESTION}{}", suggestion.id),
            "Start",
        );
        view.button(
            section,
            &format!("{HIDE_SUGGESTION}{}", suggestion.id),
            "Hide",
        );
    }
    if home.suggested_more && !state.suggestion_open {
        view.button(section, SHOW_ALL, "Show all");
    }
}

/// The Orb's recent runs, with what started each, how it ended and when,
/// then its triggers in plain words, each with a menu to remove it, and a
/// field to add one.
fn draw_activity(view: &mut View, panel: u32, orb: &Orb) {
    let runs = ai::orb_runs(&orb.id, RUNS_SHOWN).unwrap_or_default();
    if !runs.is_empty() {
        view.section_heading(panel, "activity", "Activity", None);
        let now = clock::now().instant;
        let list = view.list(panel, "orb-runs", "Runs");
        view.open_on_click(list);
        for run in &runs {
            let started = match run.started_by {
                OrbStart::You => "You",
                OrbStart::Schedule => "Schedule",
                OrbStart::Event => "Event",
            };
            let status = look::run_status(run.status, run.quiet);
            let detail = match look::ago(&run.started, &now) {
                Some(ago) => format!("{status} · {ago}"),
                None => status.to_owned(),
            };
            view.item(list, &run.id, started, Some(&detail));
        }
    }
    view.section_heading(panel, "triggers", "Triggers", None);
    if !orb.triggers.is_empty() {
        let list = view.list(panel, TRIGGERS, "Triggers");
        for (index, trigger) in orb.triggers.iter().enumerate() {
            let item = view.item(
                list,
                &format!("trigger-{index}"),
                &triggers::words(trigger),
                None,
            );
            let menu = view.menu(item, &format!("trigger-menu-{index}"), "Trigger options");
            view.menu_item(menu, &format!("{REMOVE_TRIGGER}{index}"), "Remove", true);
        }
    }
    view.editable(
        panel,
        ADD_TRIGGER,
        "Add trigger",
        "",
        EditableStyle::Add,
        false,
    );
}

/// Something you did in the panel.
pub(crate) fn handle(state: &mut State, event: Event) {
    match event {
        Event::Changed(field) if field.node == MODEL => {
            if let Value::Choice(Some(id)) = field.value
                && let Some((provider, model)) = look::model_named(&id)
            {
                choose_model(state, &provider, &model);
            }
        }
        Event::Changed(field) if field.node == EFFORT => {
            if let Value::Choice(Some(id)) = field.value
                && let Some(effort) = look::effort_named(&id)
            {
                change(state, |_| OrbChanges {
                    effort: Some(Some(effort)),
                    ..no_changes()
                });
            }
        }
        Event::Changed(field) if field.node == NAME => {
            if let Value::Text(title) = field.value
                && !title.trim().is_empty()
            {
                change(state, |_| OrbChanges {
                    title: Some(title.trim().to_owned()),
                    ..no_changes()
                });
            }
        }
        Event::Changed(field) if field.node == ADD_TRIGGER => {
            if let Value::Text(trigger) = field.value {
                change(state, |orb| {
                    let mut triggers = orb.triggers.clone();
                    triggers.push(trigger.trim().to_owned());
                    OrbChanges {
                        triggers: Some(triggers),
                        ..no_changes()
                    }
                });
            }
        }
        Event::Chosen(node) if node.starts_with(REMOVE_TRIGGER) => {
            let index = node[REMOVE_TRIGGER.len()..].parse::<usize>().ok();
            change(state, |orb| {
                let mut triggers = orb.triggers.clone();
                if let Some(index) = index.filter(|index| *index < triggers.len()) {
                    triggers.remove(index);
                }
                OrbChanges {
                    triggers: Some(triggers),
                    ..no_changes()
                }
            });
        }
        Event::Pressed(node) if node == REVIEW => {
            let orbs = ai::orbs().unwrap_or_default();
            if let Some(orb) = page::open_orb(state, &orbs) {
                state.panel_notice = ai::review_orb(&orb.id).err().map(|error| reason(&error));
            }
        }
        Event::Activated(target) if target.node == "orb-runs" => {
            state.run = Some(target.item);
            state.notice = None;
            state.panel_notice = None;
        }
        Event::Pressed(node) if node == SHOW_ALL => state.suggestion_open = true,
        Event::Pressed(node) if node.starts_with(START_SUGGESTION) => {
            start_suggestion(state, &node[START_SUGGESTION.len()..]);
        }
        Event::Pressed(node) if node.starts_with(HIDE_SUGGESTION) => {
            state.panel_notice = ai::hide_suggestion(&node[HIDE_SUGGESTION.len()..])
                .err()
                .map(|error| reason(&error));
        }
        _ => {}
    }
}

/// Point the open Orb at `model` of `provider`, and drop an effort the new
/// model doesn't take.
fn choose_model(state: &mut State, provider: &str, model: &str) {
    let models = ai::models().unwrap_or_default();
    let efforts: Vec<Effort> = models
        .iter()
        .find(|known| known.provider == provider && known.id == model)
        .map(|known| known.efforts.clone())
        .unwrap_or_default();
    change(state, |orb| OrbChanges {
        provider: Some(provider.to_owned()),
        model: Some(model.to_owned()),
        effort: orb
            .effort
            .filter(|effort| !efforts.contains(effort))
            .map(|_| None),
        ..no_changes()
    });
}

/// Change the open Orb as `changes` says for it as it stands now.
fn change(state: &mut State, changes: impl FnOnce(&Orb) -> OrbChanges) {
    let orbs = ai::orbs().unwrap_or_default();
    let Some(orb) = page::open_orb(state, &orbs) else {
        return;
    };
    let was_running = orb.state != OrbState::Review;
    state.panel_notice = match ai::update_orb(&orb.id, &changes(&orb), &orb.revision) {
        // What a plugin adds waits for your approval on Noura's sheet,
        // such as a new trigger, so open it now.
        Ok(changed) if was_running && changed.state == OrbState::Review => {
            ai::review_orb(&changed.id)
                .err()
                .map(|error| reason(&error))
        }
        Ok(_) => None,
        Err(plugin_sdk::Error::RevisionConflict(_)) => {
            Some("The Orb changed elsewhere. Showing the latest version.".to_owned())
        }
        Err(error) => Some(reason(&error)),
    };
}

/// Run the default Orb on suggestion `id` and open its run view.
fn start_suggestion(state: &mut State, id: &str) {
    state.panel_notice = None;
    match ai::start_suggestion(id) {
        Ok(run) => {
            state.orb = None;
            state.chat = Some(run.chat.clone());
            state.new_chat = false;
            state.runs.insert(run.chat.clone(), run.id.clone());
            state.run = Some(run.id);
        }
        Err(error) => state.panel_notice = Some(reason(&error)),
    }
}
