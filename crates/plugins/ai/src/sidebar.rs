//! The Orbs page's sidebar section: Home with how many things wait for
//! you, then every Orb, the default Orb first, each with its avatar and a
//! dot when it works, waits or failed. Selecting Home opens Home, and
//! selecting an Orb opens its thread.

use plugin_sdk::{
    Event, Node, View,
    ai::{self, Orb, OrbRunStatus},
};

use crate::{State, look, reason};

/// The node IDs events name.
const HOME: &str = "home-list";
const HOME_ITEM: &str = "home-item";
pub(crate) const ORBS: &str = "orbs";

/// Whether the Orb's last run failed.
fn failed(orb: &Orb) -> bool {
    orb.id != look::DEFAULT_ORB
        && ai::orb_runs(&orb.id, 1)
            .ok()
            .and_then(|runs| runs.into_iter().next())
            .is_some_and(|run| run.status == OrbRunStatus::Failed)
}

pub(crate) fn sidebar(state: &State) -> Vec<Node> {
    let mut view = View::panel("ai-orbs", Some("Orbs"));
    let waiting = ai::home().map(|home| home.waiting).unwrap_or_default();
    let home = view.list(View::ROOT, HOME, "Home");
    view.open_on_click(home);
    let count = (waiting > 0).then(|| waiting.to_string());
    view.item(home, HOME_ITEM, "Home", count.as_deref());
    if state.home {
        view.select(home, HOME_ITEM);
    }
    match ai::orbs() {
        Ok(orbs) => {
            let list = view.list(View::ROOT, ORBS, "Orbs");
            view.open_on_click(list);
            for orb in &orbs {
                let item = view.item(list, &orb.id, &orb.title, None);
                view.avatar(item, look::avatar(orb));
                if let Some((label, color)) = look::status(orb, failed(orb)) {
                    view.status(item, label, color);
                }
            }
            let shown = state.orb.as_deref().unwrap_or(look::DEFAULT_ORB);
            if !state.home && orbs.iter().any(|orb| orb.id == shown) {
                view.select(list, shown);
            }
        }
        Err(error) => {
            view.text(View::ROOT, "orbs-problem", &reason(&error));
        }
    }
    view.into_nodes()
}

/// Handle `event` when it's the sidebar's, and say whether it was.
pub(crate) fn handle(state: &mut State, event: &Event) -> bool {
    match event {
        Event::Selected(target) | Event::Activated(target) if target.node == HOME => {
            state.home = true;
            state.home_notice = None;
            state.naming = false;
            state.renaming = None;
            state.run = None;
        }
        Event::Selected(target) | Event::Activated(target) if target.node == ORBS => {
            state.home = false;
            state.orb = (target.item != look::DEFAULT_ORB).then(|| target.item.clone());
            state.notice = None;
            state.panel_notice = None;
            state.naming = false;
            state.renaming = None;
            state.run = None;
        }
        _ => return false,
    }
    true
}
