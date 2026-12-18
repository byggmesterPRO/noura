//! Noura's interface icons: Lucide's outlines on a 24-unit grid, rendered
//! bolder with subtle fills on closed shapes when active (or filled solid for
//! the orb). Each icon renders once per size and stays as a texture, tinted
//! where it draws.

mod lucide;

use std::{collections::HashMap, sync::Arc};

use egui::{
    Color32, ColorImage, Context, Id, Painter, Rect, TextureHandle, TextureOptions,
    emath::GuiRounding as _, pos2,
};
use resvg::{tiny_skia, usvg};

/// An icon's Lucide SVG elements on a 24-unit grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Icon {
    name: &'static str,
    elements: &'static [&'static str],
    solid: bool,
}

/// The icon of a page or plugin of `kind`: the kernel's Files page and
/// the plugins Noura ships have their own, and another plugin's has none.
pub(crate) fn of_kind(kind: app_core::PageKind) -> Option<Icon> {
    use app_core::PageKind;
    Some(match kind {
        PageKind::Files => FILES,
        PageKind::Tasks => TASKS,
        PageKind::Calendar => CALENDAR,
        PageKind::Projects => PROJECTS,
        PageKind::Ai => AI,
        PageKind::Speech => BROADCAST,
        PageKind::Other => return None,
    })
}

/// The icon of the page `page_id`, or `None` for another plugin's page.
pub(crate) fn of_page(page_id: &str) -> Option<Icon> {
    of_kind(app_core::PageKind::of_page(page_id))
}

macro_rules! icons {
    ($($name:ident => $elements:ident $(, $solid:expr)?;)*) => {
        $(pub(crate) const $name: Icon = Icon {
            name: stringify!($name),
            elements: lucide::$elements,
            solid: false $(|| $solid)?,
        };)*
    };
}

icons! {
    FILES => FILES;
    TASKS => SQUARE_CHECK;
    CALENDAR => CALENDAR;
    // An orb: a ring, filled solid while its page shows.
    AI => CIRCLE, true;
    PROJECTS => FOLDER_KANBAN;
    SEARCH => SEARCH;
    SETTINGS => SETTINGS;
    FOLDER => FOLDER;
    FOLDER_OPEN => FOLDER_OPEN;
    NOTE => FILE_TEXT;
    PDF => FILE_TYPE;
    IMAGE => FILE_IMAGE;
    CARET_RIGHT => CHEVRON_RIGHT;
    CARET_DOWN => CHEVRON_DOWN;
    NEW_NOTE => SQUARE_PEN;
    NEW_FOLDER => FOLDER_PLUS;
    COLLAPSE => CHEVRONS_DOWN_UP;
    DONE => CIRCLE_CHECK;
    PLUS => PLUS;
    CLOSE => X;
    CARET_LEFT => CHEVRON_LEFT;
    CALENDAR_BLANK => CALENDAR;
    TEXT_AA => A_LARGE_SMALL;
    KEYBOARD => KEYBOARD;
    USER_CIRCLE => CIRCLE_USER;
    FOLDER_SIMPLE => FOLDER;
    PUZZLE_PIECE => PUZZLE;
    PLUGS_CONNECTED => PLUG;
    ARROWS_CLOCKWISE => REFRESH_CW;
    INFO => INFO;
    SUN => SUN;
    MOON => MOON;
    DESKTOP => MONITOR;
    ARROW_UP_RIGHT => ARROW_UP_RIGHT;
    COPY => COPY;
    CHECK => CHECK;
    WARNING => TRIANGLE_EXCLAMATION_POINT;
    CIRCLE => CIRCLE, true;
    FILE => FILE;
    SEND => SEND;
    MORE => ELLIPSIS;
    TRASH => TRASH;
    FOLDER_PLUS => FOLDER_PLUS;
    STOP => SQUARE;
    SPINNER => LOADER_CIRCLE;
    BACK => ARROW_LEFT;
    FAILED => CIRCLE_X;
    KEY => KEY_ROUND;
    DOWNLOAD => DOWNLOAD;
    TRANSLATE => LANGUAGES;
    BROADCAST => RADIO;
}

/// Draw `icon` in `rect`, in `color`, filled when `filled`, centred and
/// on the pixel grid: each of the texture's pixels covers one screen pixel,
/// where an icon that started half a pixel in would draw soft and dim.
pub(crate) fn paint(painter: &Painter, icon: Icon, rect: Rect, color: Color32, filled: bool) {
    let pixels_per_point = painter.pixels_per_point();
    let side = (rect.width().min(rect.height()) * pixels_per_point).round() as u32;
    let Some(texture) = texture(painter.ctx(), icon, filled, side) else {
        return;
    };
    let size = egui::Vec2::splat(side as f32 / pixels_per_point);
    let corner = (rect.center() - size / 2.0).round_to_pixels(pixels_per_point);
    let square = Rect::from_min_size(corner, size);
    painter.image(
        texture.id(),
        square,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        color,
    );
}

type Cache = Arc<egui::mutex::Mutex<HashMap<(&'static str, bool, u32), TextureHandle>>>;

fn texture(ctx: &Context, icon: Icon, filled: bool, side: u32) -> Option<TextureHandle> {
    if side == 0 {
        return None;
    }
    let cache: Cache = ctx.data_mut(|data| data.get_temp_mut_or_default::<Cache>(Id::NULL).clone());
    let key = (icon.name, filled, side);
    if let Some(texture) = cache.lock().get(&key) {
        return Some(texture.clone());
    }
    let image = render(icon.elements, filled, icon.solid, side)?;
    let texture = ctx.load_texture(
        format!("icon-{}-{filled}-{side}", icon.name),
        image,
        TextureOptions::LINEAR,
    );
    cache.lock().insert(key, texture.clone());
    Some(texture)
}

fn is_closed_element(element: &str) -> bool {
    element.starts_with("<rect ")
        || element.starts_with("<circle ")
        || element.starts_with("<ellipse ")
        || element.starts_with("<polygon ")
        || (element.starts_with("<path ")
            && (element.ends_with(r#"z"/>"#) || element.ends_with(r#"Z"/>"#)))
}

/// Render `elements` white on a transparent square `side` pixels wide.
fn render(elements: &[&str], filled: bool, solid: bool, side: u32) -> Option<ColorImage> {
    let body: String = elements
        .iter()
        .map(|element| {
            if filled && !solid && !element.contains("fill=") && is_closed_element(element) {
                element.replacen("/>", r#" fill="white" fill-opacity="0.16"/>"#, 1)
            } else {
                (*element).to_owned()
            }
        })
        .collect();
    let (fill, stroke_width) = if filled && solid {
        ("white", "1.85")
    } else if filled {
        ("none", "2.25")
    } else {
        ("none", "1.85")
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="{fill}" stroke="white" stroke-width="{stroke_width}" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    );
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(side, side)?;
    let scale = side as f32 / 24.0;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Some(ColorImage::from_rgba_premultiplied(
        [side as usize, side as usize],
        pixmap.data(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rail, the side panel's menus and the plugin list draw a page
    /// with the same icon, chosen by its plugin, so a third-party page
    /// whose ID holds a shipped page's name keeps its own symbol.
    #[test]
    fn a_page_s_icon_follows_its_plugin() {
        assert_eq!(of_page(app_core::FILES_PAGE), Some(FILES));
        assert_eq!(of_page("plugin:tasks:tasks"), Some(TASKS));
        assert_eq!(of_page("plugin:calendar:calendar"), Some(CALENDAR));
        assert_eq!(of_page("plugin:acme:tasks"), None);
        assert_eq!(of_page("plugin:my-tasks:board"), None);
    }

    #[test]
    fn every_icon_renders_something_in_both_forms() {
        for icon in [
            FILES,
            TASKS,
            CALENDAR,
            AI,
            PROJECTS,
            SEARCH,
            SETTINGS,
            FOLDER,
            FOLDER_OPEN,
            NOTE,
            PDF,
            IMAGE,
            CARET_RIGHT,
            CARET_DOWN,
            NEW_NOTE,
            NEW_FOLDER,
            COLLAPSE,
            DONE,
            PLUS,
            CLOSE,
            CARET_LEFT,
            CALENDAR_BLANK,
            TEXT_AA,
            KEYBOARD,
            USER_CIRCLE,
            FOLDER_SIMPLE,
            PUZZLE_PIECE,
            PLUGS_CONNECTED,
            ARROWS_CLOCKWISE,
            INFO,
            SUN,
            MOON,
            DESKTOP,
            ARROW_UP_RIGHT,
            COPY,
            CHECK,
            WARNING,
            CIRCLE,
            FILE,
            SEND,
            MORE,
            TRASH,
            FOLDER_PLUS,
            STOP,
            SPINNER,
            BACK,
            FAILED,
            KEY,
            DOWNLOAD,
            TRANSLATE,
            BROADCAST,
        ] {
            for filled in [false, true] {
                let image = render(icon.elements, filled, icon.solid, 24).expect(icon.name);
                assert!(
                    image.pixels.iter().any(|pixel| pixel.a() > 0),
                    "{} (filled={filled})",
                    icon.name
                );
            }
        }
        let regular_ai = render(AI.elements, false, AI.solid, 24).expect("AI regular");
        let filled_ai = render(AI.elements, true, AI.solid, 24).expect("AI filled");
        let opaque =
            |image: &ColorImage| image.pixels.iter().filter(|pixel| pixel.a() > 200).count();
        assert!(opaque(&filled_ai) > opaque(&regular_ai));

        let regular_tasks = render(TASKS.elements, false, TASKS.solid, 24).expect("TASKS regular");
        let filled_tasks = render(TASKS.elements, true, TASKS.solid, 24).expect("TASKS filled");
        assert_ne!(regular_tasks.pixels, filled_tasks.pixels);
    }
}
