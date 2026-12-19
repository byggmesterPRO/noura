//! The Orbs page's sidebar section: every Orb, the default Orb first,
//! each with its avatar and a dot when it works, waits or failed, followed
//! by New orb, then the default Orb's plain Chats with New chat. Selecting
//! an Orb or a chat opens its thread.

use plugin_sdk::{
    Event, Node, View,
    ai::{self, Chat, Orb, OrbRunStatus, Retention},
};

use crate::{State, look, reason};

/// The node IDs events name.
const NEW_ORB: &str = "new-orb";
const ORB_NAME: &str = "orb-new-name";
pub(crate) const ORBS: &str = "orbs";
const NEW_CHAT: &str = "new-chat";
const NEW_CHAT_DRAFT: &str = "new-chat-draft";
pub(crate) const CHATS: &str = "chats";
const CHAT_NAME: &str = "chat-name";

/// The menu items of a chat, each followed by the chat's ID, a colon and
/// the revision of its `chat.md` the menu showed, which the change
/// carries: a chat that changed elsewhere since keeps that change.
const RENAME: &str = "rename:";
const KEEP: &str = "keep:";
const EPHEMERAL: &str = "ephemeral:";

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
    let chats: Vec<Chat> = ai::chats()
        .unwrap_or_default()
        .into_iter()
        .filter(|chat| chat.orb.is_none())
        .collect();
    let shown_chat = if state.in_chats && state.orb.is_none() {
        if state.new_chat {
            Some(NEW_CHAT_DRAFT)
        } else {
            state
                .chat
                .as_deref()
                .filter(|id| chats.iter().any(|chat| chat.id == *id))
                .or_else(|| chats.first().map(|chat| chat.id.as_str()))
        }
    } else {
        None
    };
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
            let shown_orb = state.orb.as_deref().unwrap_or(look::DEFAULT_ORB);
            if !state.in_chats && orbs.iter().any(|orb| orb.id == shown_orb) {
                view.select(list, shown_orb);
            }
        }
        Err(error) => {
            view.text(View::ROOT, "orbs-problem", &reason(&error));
        }
    }
    if state.naming {
        view.name_field(View::ROOT, ORB_NAME, "Orb name", "");
    }
    view.button(View::ROOT, NEW_ORB, "New orb");

    let list = view.list(View::ROOT, CHATS, "Chats");
    view.open_on_click(list);
    if state.in_chats && state.new_chat {
        view.item(list, NEW_CHAT_DRAFT, "New chat", None);
    }
    for chat in &chats {
        let item = view.item(list, &chat.id, &chat.title, None);
        if state
            .renaming
            .as_ref()
            .is_some_and(|(renaming, _)| renaming == &chat.id)
        {
            view.name_field(item, CHAT_NAME, "Chat name", &chat.title);
        } else {
            draw_chat_menu(&mut view, item, chat);
        }
    }
    // A new chat isn't listed until its first message goes out.
    if let Some(shown) = shown_chat {
        view.select(list, shown);
    }
    view.button(View::ROOT, NEW_CHAT, "New chat");

    if let Some(notice) = &state.sidebar_notice {
        view.text(View::ROOT, "orbs-notice", notice);
    }
    view.into_nodes()
}

/// The menu of a chat: rename it, or choose how long Noura keeps it.
fn draw_chat_menu(view: &mut View, item: u32, chat: &Chat) {
    let menu = view.menu(item, &format!("menu:{}", chat.id), "Chat options");
    let item = |action: &str| format!("{action}{}:{}", chat.id, chat.revision);
    view.menu_item(menu, &item(RENAME), "Rename", true);
    view.separator(menu, &format!("separator:{}", chat.id));
    view.menu_item(
        menu,
        &item(KEEP),
        "Keep until I delete it",
        chat.retention != Retention::Permanent,
    );
    view.menu_item(
        menu,
        &item(EPHEMERAL),
        "Remove after 30 days",
        chat.retention != Retention::Ephemeral,
    );
}

/// Handle `event` when it's the sidebar's, and say whether it was.
pub(crate) fn handle(state: &mut State, event: &Event) -> bool {
    match event {
        Event::Pressed(node) if node == NEW_ORB => {
            state.naming = true;
            state.renaming = None;
            state.sidebar_notice = None;
        }
        Event::Named(naming) if naming.node == ORB_NAME => {
            state.naming = false;
            match ai::create_orb(&naming.name) {
                Ok(orb) => {
                    state.orb = Some(orb.id);
                    state.in_chats = false;
                    state.new_chat = false;
                    state.routine_custom = false;
                    state.routine_schedule = None;
                    state.notice = None;
                    state.sidebar_notice = None;
                    state.run = None;
                    // A new Orb's model and effort wait in its panel.
                    state.panel = true;
                }
                Err(error) => state.sidebar_notice = Some(reason(&error)),
            }
        }
        Event::Cancelled(node) if node == ORB_NAME => state.naming = false,
        Event::Pressed(node) if node == NEW_CHAT => {
            state.in_chats = true;
            state.orb = None;
            state.chat = None;
            state.new_chat = true;
            state.panel = false;
            state.routine_custom = false;
            state.routine_schedule = None;
            state.notice = None;
            state.sidebar_notice = None;
            state.naming = false;
            state.renaming = None;
            state.run = None;
        }
        Event::Selected(target) | Event::Activated(target) if target.node == ORBS => {
            state.in_chats = false;
            state.orb = (target.item != look::DEFAULT_ORB).then(|| target.item.clone());
            state.new_chat = false;
            state.routine_custom = false;
            state.routine_schedule = None;
            state.notice = None;
            state.panel_notice = None;
            state.naming = false;
            state.renaming = None;
            state.run = None;
        }
        Event::Selected(target) | Event::Activated(target) if target.node == CHATS => {
            state.in_chats = true;
            state.orb = None;
            if target.item == NEW_CHAT_DRAFT {
                state.chat = None;
                state.new_chat = true;
            } else {
                state.chat = Some(target.item.clone());
                state.new_chat = false;
                state.routine_custom = false;
                state.routine_schedule = None;
            }
            state.notice = None;
            state.panel_notice = None;
            state.naming = false;
            state.renaming = None;
            state.run = None;
        }
        Event::Chosen(node) => {
            let chosen = |action: &str| {
                node.strip_prefix(action)
                    .and_then(|rest| rest.split_once(':'))
                    .map(|(chat, revision)| (chat.to_owned(), revision.to_owned()))
            };
            if let Some(chat) = chosen(RENAME) {
                state.renaming = Some(chat);
            } else if let Some((chat, revision)) = chosen(KEEP) {
                keep(state, &chat, &revision, Retention::Permanent);
            } else if let Some((chat, revision)) = chosen(EPHEMERAL) {
                keep(state, &chat, &revision, Retention::Ephemeral);
            } else {
                return false;
            }
        }
        Event::Named(naming) if naming.node == CHAT_NAME => rename(state, &naming.name),
        Event::Cancelled(node) if node == CHAT_NAME => state.renaming = None,
        _ => return false,
    }
    true
}

/// Give the chat you rename the name `title`. A chat that changed
/// elsewhere since you chose Rename keeps that change, and the sidebar
/// says so.
fn rename(state: &mut State, title: &str) {
    let Some((chat, revision)) = state.renaming.take() else {
        return;
    };
    state.sidebar_notice = ai::rename_chat(&chat, title, &revision)
        .err()
        .map(|error| reason(&error));
}

/// Keep the chat `chat` as `retention` says, unless it changed elsewhere
/// since its `chat.md` held `revision`.
fn keep(state: &mut State, chat: &str, revision: &str, retention: Retention) {
    state.sidebar_notice = ai::set_retention(chat, retention, revision)
        .err()
        .map(|error| reason(&error));
}
