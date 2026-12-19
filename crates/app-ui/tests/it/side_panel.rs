//! The side panel's file browser through AccessKit: its own open folders,
//! its filter, and a file that opens in the side panel as a tab drawn as
//! the tab bar draws its tabs.

use crate::support;
use egui::{Event, Modifiers, PointerButton, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{By, NodeT, Queryable},
};
use support::{FakePicker, create_workspace, harness, settle};

type Ui = Harness<'static, app_ui::NouraUi>;

fn opened(app_data: &std::path::Path, folder: &std::path::Path) -> Ui {
    create_workspace(app_data, folder);
    std::fs::create_dir_all(folder.join("Plans")).unwrap();
    std::fs::write(folder.join("Plans/Garden.md"), b"g").unwrap();
    std::fs::write(folder.join("Inbox.md"), b"i").unwrap();
    let mut harness = harness(app_data, FakePicker::default());
    settle(&mut harness);
    harness
}

/// The names the side panel's menu lists.
fn listed(harness: &Ui) -> Vec<String> {
    harness
        .get_by_role_and_label(Role::Navigation, "Side panel navigation")
        .query_all(By::new().role(Role::TreeItem))
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

#[test]
fn the_side_panel_browses_and_filters_files_and_opens_one_beside_the_note() {
    let app_data = tempfile::tempdir().unwrap();
    let parent = tempfile::tempdir().unwrap();
    let mut harness = opened(app_data.path(), &parent.path().join("Garden"));

    harness
        .get_by_role_and_label(Role::Button, "Show side panel")
        .click();
    settle(&mut harness);
    harness.get_by_label("Open a page");
    assert!(
        harness
            .query_by_label("Choose a page to show in the side panel.")
            .is_none()
    );
    harness
        .get_by_role_and_label(Role::Button, "Show side panel navigation")
        .click();
    settle(&mut harness);
    assert_eq!(listed(&harness), ["Plans", "Inbox"]);

    // A folder opens in the side panel only.
    harness
        .get_by_role_and_label(Role::Navigation, "Side panel navigation")
        .get_by_role_and_label(Role::TreeItem, "Plans")
        .click();
    settle(&mut harness);
    assert_eq!(listed(&harness), ["Plans", "Garden", "Inbox"]);
    assert!(
        harness
            .get_by_role_and_label(Role::Tree, "Files")
            .query_by_role_and_label(Role::TreeItem, "Garden")
            .is_none(),
        "the sidebar's folder stays closed"
    );

    let filter = harness.get_by_label("Filter files");
    filter.focus();
    filter.type_text("gard");
    settle(&mut harness);
    assert_eq!(listed(&harness), ["Garden"]);

    harness
        .get_by_role_and_label(Role::Navigation, "Side panel navigation")
        .get_by_role_and_label(Role::TreeItem, "Garden")
        .click();
    settle(&mut harness);
    // The side tab is the tab bar's: selected, reached by the keyboard,
    // and closed by its button.
    let tab = harness
        .get_by_role_and_label(Role::Complementary, "Side panel")
        .get_by_role_and_label(Role::Tab, "Garden");
    assert!(tab.accesskit_node().is_selected().unwrap_or(false));
    tab.focus();
    settle(&mut harness);
    assert!(
        harness
            .get_by_role_and_label(Role::Complementary, "Side panel")
            .get_by_role_and_label(Role::Tab, "Garden")
            .accesskit_node()
            .is_focused()
    );
    harness
        .get_by_role_and_label(Role::Complementary, "Side panel")
        .get_by_role_and_label(Role::Button, "Close Garden")
        .click();
    settle(&mut harness);
    assert!(
        harness
            .get_by_role_and_label(Role::Complementary, "Side panel")
            .query_by_role_and_label(Role::Tab, "Garden")
            .is_none()
    );
}

#[test]
fn hiding_the_side_panel_does_not_flash_show_side_panel_in_the_same_frame() {
    let app_data = tempfile::tempdir().unwrap();
    let parent = tempfile::tempdir().unwrap();
    let mut harness = opened(app_data.path(), &parent.path().join("Garden"));

    harness
        .get_by_role_and_label(Role::Button, "Show side panel")
        .click();
    settle(&mut harness);

    let hide_center = harness
        .get_by_role_and_label(Role::Button, "Hide side panel")
        .rect()
        .center();
    harness.event(Event::PointerMoved(hide_center));
    harness.step();
    harness.event(Event::PointerButton {
        pos: hide_center,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.step();
    harness.event(Event::PointerButton {
        pos: hide_center,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    // Single frame on click release: side_panel::show toggled layout off,
    // and title_bar_end must not draw a 1-frame ghost Show side panel button.
    harness.step();
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Show side panel")
            .is_none(),
        "Show side panel flashed in the same frame Hide side panel was clicked"
    );

    settle(&mut harness);
    assert!(
        harness
            .query_by_role_and_label(Role::Button, "Hide side panel")
            .is_none()
    );
    harness.get_by_role_and_label(Role::Button, "Show side panel");
}
