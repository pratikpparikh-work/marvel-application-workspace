use std::collections::HashSet;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::types::{
    AddRosterCharacterRequest, CharacterSummary, CreateRosterRequest, RosterResponse,
    UpdateRosterRequest,
};
use crate::api::ApiClient;
use crate::components::common::toast::{ToastStore, ToastType};
use crate::stores::auth_store::AuthStore;
use crate::util::sleep_ms;

const UNDO_WINDOW_MS: u64 = 5000;

#[derive(Clone, Debug, PartialEq)]
pub enum UndoAction {
    RestoreRoster {
        roster: RosterResponse,
        ticket: u64,
    },
    RestoreCharacter {
        id: String,
        ticket: u64,
    },
    ReAddRosterMember {
        roster_id: String,
        character: CharacterSummary,
    },
    RestoreFavorite {
        character: CharacterSummary,
    },
}

#[derive(Clone, Copy, PartialEq)]
pub struct Library {
    pub favorites: Signal<HashSet<String>>,
    pub favorite_items: Signal<Vec<CharacterSummary>>,
    pub rosters: Signal<Vec<RosterResponse>>,
    pub loaded: Signal<bool>,
    pub hidden: Signal<HashSet<String>>,
    cancelled: Signal<HashSet<u64>>,
    next_ticket: Signal<u64>,
    api: Signal<ApiClient>,
    toasts: Signal<ToastStore>,
    auth: Signal<AuthStore>,
}

fn is_unauthorized(error: &str) -> bool {
    error.contains("UNAUTHORIZED") || error.contains("HTTP 401")
}

impl Library {
    fn client(&self) -> ApiClient {
        self.api.read().clone()
    }

    fn toast(&self, message: impl Into<String>, toast_type: ToastType) {
        let mut toasts = self.toasts;
        let duration = if toast_type == ToastType::Error {
            6000
        } else {
            3000
        };
        toasts
            .write()
            .add(message.into(), toast_type, Some(duration));
    }

    fn toast_undo(&self, message: impl Into<String>, undo: UndoAction) {
        let mut toasts = self.toasts;
        toasts
            .write()
            .add_with_undo(message.into(), undo, UNDO_WINDOW_MS);
    }

    fn ticket(&self) -> u64 {
        let mut next = self.next_ticket;
        let id = *next.read() + 1;
        next.set(id);
        id
    }

    fn take_cancelled(&self, ticket: u64) -> bool {
        let mut cancelled = self.cancelled;
        let was_cancelled = cancelled.write().remove(&ticket);
        was_cancelled
    }

    pub fn is_hidden(&self, id: &str) -> bool {
        self.hidden.read().contains(id)
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.read().contains(id)
    }

    pub fn roster(&self, id: &str) -> Option<RosterResponse> {
        self.rosters.read().iter().find(|r| r.id == id).cloned()
    }

    pub fn rosters_with(&self, character_id: &str) -> Vec<RosterResponse> {
        self.rosters
            .read()
            .iter()
            .filter(|r| r.characters.iter().any(|c| c.id == character_id))
            .cloned()
            .collect()
    }

    pub fn reload(&self) {
        let lib = *self;
        let client = self.client();
        if client.token().is_none() {
            return;
        }
        spawn_forever(async move {
            let favorites = client.list_favorites(1, 100).await;
            let rosters = client.list_rosters(1, 100).await;
            let mut unauthorized = false;
            match favorites {
                Ok(page) => {
                    let mut ids = lib.favorites;
                    let mut items = lib.favorite_items;
                    ids.set(page.data.iter().map(|c| c.id.clone()).collect());
                    items.set(page.data);
                }
                Err(e) => unauthorized |= is_unauthorized(&e),
            }
            match rosters {
                Ok(page) => {
                    let mut rosters = lib.rosters;
                    rosters.set(page.data);
                }
                Err(e) => unauthorized |= is_unauthorized(&e),
            }
            if unauthorized {
                lib.sign_out_expired();
            }
            let mut loaded = lib.loaded;
            loaded.set(true);
        });
    }

    fn sign_out_expired(&self) {
        let mut auth = self.auth;
        let mut api = self.api;
        auth.with_mut(|s| s.logout());
        api.with_mut(|a| a.clear_token());
        AuthStore::clear_token();
        self.toast(
            "Your session expired. Please sign in again.",
            ToastType::Info,
        );
    }

    pub fn clear(&self) {
        let (mut f, mut fi, mut r, mut l) = (
            self.favorites,
            self.favorite_items,
            self.rosters,
            self.loaded,
        );
        f.set(HashSet::new());
        fi.set(Vec::new());
        r.set(Vec::new());
        l.set(false);
    }

    fn set_favorite_local(&self, character: &CharacterSummary, on: bool) {
        let mut ids = self.favorites;
        let mut items = self.favorite_items;
        if on {
            ids.write().insert(character.id.clone());
            if !items.read().iter().any(|c| c.id == character.id) {
                items.write().insert(0, character.clone());
            }
        } else {
            ids.write().remove(&character.id);
            items.write().retain(|c| c.id != character.id);
        }
    }

    pub fn toggle_favorite(&self, character: CharacterSummary) {
        let lib = *self;
        let currently = self.is_favorite(&character.id);
        self.set_favorite_local(&character, !currently);
        let client = self.client();
        spawn_forever(async move {
            let result = if currently {
                client.remove_favorite(&character.id).await
            } else {
                client.add_favorite(&character.id).await
            };
            match result {
                Ok(()) if currently => lib.toast_undo(
                    format!("Removed {} from favorites", character.alias),
                    UndoAction::RestoreFavorite { character },
                ),
                Ok(()) => {}
                Err(e) => {
                    lib.set_favorite_local(&character, currently);
                    lib.toast(format!("Couldn't update favorites: {e}"), ToastType::Error);
                }
            }
        });
    }

    pub fn create_roster(&self, name: String, first_member: Option<CharacterSummary>) {
        let name = name.trim().to_string();
        if name.is_empty() {
            return;
        }
        let lib = *self;
        let temp_id = format!("pending-{}", self.ticket());
        let mut rosters = self.rosters;
        rosters.write().insert(
            0,
            RosterResponse {
                id: temp_id.clone(),
                user_id: String::new(),
                name: name.clone(),
                characters: first_member.iter().cloned().collect(),
                created_at: String::new(),
                updated_at: String::new(),
            },
        );
        let client = self.client();
        spawn_forever(async move {
            match client
                .create_roster(&CreateRosterRequest { name: name.clone() })
                .await
            {
                Ok(mut created) => {
                    if let Some(member) = first_member.clone() {
                        let req = AddRosterCharacterRequest {
                            character_id: member.id.clone(),
                        };
                        match client.add_roster_character(&created.id, &req).await {
                            Ok(_) => created.characters.push(member),
                            Err(e) => lib.toast(
                                format!("Roster created, but adding failed: {e}"),
                                ToastType::Error,
                            ),
                        }
                    }
                    let mut rosters = lib.rosters;
                    if let Some(slot) = rosters.write().iter_mut().find(|r| r.id == temp_id) {
                        *slot = created;
                    }
                    let message = match first_member {
                        Some(m) => format!("Created {name} with {}", m.alias),
                        None => format!("Created roster {name}"),
                    };
                    lib.toast(message, ToastType::Success);
                }
                Err(e) => {
                    let mut rosters = lib.rosters;
                    rosters.write().retain(|r| r.id != temp_id);
                    lib.toast(format!("Couldn't create roster: {e}"), ToastType::Error);
                }
            }
        });
    }

    pub fn rename_roster(&self, id: String, name: String) {
        let name = name.trim().to_string();
        let Some(previous) = self.roster(&id) else {
            return;
        };
        if name.is_empty() || name == previous.name {
            return;
        }
        let lib = *self;
        let mut rosters = self.rosters;
        if let Some(r) = rosters.write().iter_mut().find(|r| r.id == id) {
            r.name = name.clone();
        }
        let client = self.client();
        spawn_forever(async move {
            if let Err(e) = client
                .update_roster(&id, &UpdateRosterRequest { name })
                .await
            {
                let mut rosters = lib.rosters;
                if let Some(r) = rosters.write().iter_mut().find(|r| r.id == id) {
                    r.name = previous.name.clone();
                }
                lib.toast(format!("Couldn't rename roster: {e}"), ToastType::Error);
            }
        });
    }

    pub fn add_to_roster(&self, roster_id: String, character: CharacterSummary) {
        let Some(roster) = self.roster(&roster_id) else {
            return;
        };
        if roster.characters.iter().any(|c| c.id == character.id) {
            self.toast(
                format!("{} is already in {}", character.alias, roster.name),
                ToastType::Info,
            );
            return;
        }
        let lib = *self;
        let mut rosters = self.rosters;
        if let Some(r) = rosters.write().iter_mut().find(|r| r.id == roster_id) {
            r.characters.push(character.clone());
        }
        let client = self.client();
        spawn_forever(async move {
            let req = AddRosterCharacterRequest {
                character_id: character.id.clone(),
            };
            match client.add_roster_character(&roster_id, &req).await {
                Ok(_) => lib.toast(
                    format!("Added {} to {}", character.alias, roster.name),
                    ToastType::Success,
                ),
                Err(e) => {
                    let mut rosters = lib.rosters;
                    if let Some(r) = rosters.write().iter_mut().find(|r| r.id == roster_id) {
                        r.characters.retain(|c| c.id != character.id);
                    }
                    lib.toast(
                        format!("Couldn't add {}: {e}", character.alias),
                        ToastType::Error,
                    );
                }
            }
        });
    }

    pub fn remove_from_roster(&self, roster_id: String, character: CharacterSummary) {
        let lib = *self;
        let mut rosters = self.rosters;
        let mut index = None;
        if let Some(r) = rosters.write().iter_mut().find(|r| r.id == roster_id) {
            index = r.characters.iter().position(|c| c.id == character.id);
            r.characters.retain(|c| c.id != character.id);
        }
        let client = self.client();
        spawn_forever(async move {
            match client
                .remove_roster_character(&roster_id, &character.id)
                .await
            {
                Ok(_) => lib.toast_undo(
                    format!("Removed {}", character.alias),
                    UndoAction::ReAddRosterMember {
                        roster_id,
                        character,
                    },
                ),
                Err(e) => {
                    let mut rosters = lib.rosters;
                    if let Some(r) = rosters.write().iter_mut().find(|r| r.id == roster_id) {
                        let at = index.unwrap_or(r.characters.len()).min(r.characters.len());
                        r.characters.insert(at, character.clone());
                    }
                    lib.toast(
                        format!("Couldn't remove {}: {e}", character.alias),
                        ToastType::Error,
                    );
                }
            }
        });
    }

    pub fn delete_roster(&self, id: String) {
        let Some(roster) = self.roster(&id) else {
            return;
        };
        let lib = *self;
        let ticket = self.ticket();
        let mut hidden = self.hidden;
        hidden.write().insert(id.clone());
        self.toast_undo(
            format!("Deleted {}", roster.name),
            UndoAction::RestoreRoster {
                roster: roster.clone(),
                ticket,
            },
        );
        let client = self.client();
        spawn_forever(async move {
            sleep_ms(UNDO_WINDOW_MS).await;
            if lib.take_cancelled(ticket) {
                return;
            }
            match client.delete_roster(&id).await {
                Ok(_) => {
                    let mut rosters = lib.rosters;
                    rosters.write().retain(|r| r.id != id);
                }
                Err(e) => lib.toast(format!("Couldn't delete roster: {e}"), ToastType::Error),
            }
            let mut hidden = lib.hidden;
            hidden.write().remove(&id);
        });
    }

    pub fn delete_character(&self, id: String, alias: String) {
        let lib = *self;
        let ticket = self.ticket();
        let mut hidden = self.hidden;
        hidden.write().insert(id.clone());
        self.toast_undo(
            format!("Deleted {alias}"),
            UndoAction::RestoreCharacter {
                id: id.clone(),
                ticket,
            },
        );
        let client = self.client();
        spawn_forever(async move {
            sleep_ms(UNDO_WINDOW_MS).await;
            if lib.take_cancelled(ticket) {
                return;
            }
            match client.delete_character(&id).await {
                Ok(_) => {
                    let mut favorites = lib.favorites;
                    let mut items = lib.favorite_items;
                    let mut rosters = lib.rosters;
                    favorites.write().remove(&id);
                    items.write().retain(|c| c.id != id);
                    for r in rosters.write().iter_mut() {
                        r.characters.retain(|c| c.id != id);
                    }
                }
                Err(e) => {
                    lib.toast(format!("Couldn't delete {alias}: {e}"), ToastType::Error);
                    let mut hidden = lib.hidden;
                    hidden.write().remove(&id);
                }
            }
        });
    }

    pub fn undo(&self, action: UndoAction) {
        match action {
            UndoAction::RestoreRoster { roster, ticket } => {
                let mut cancelled = self.cancelled;
                cancelled.write().insert(ticket);
                let mut hidden = self.hidden;
                hidden.write().remove(&roster.id);
            }
            UndoAction::RestoreCharacter { id, ticket } => {
                let mut cancelled = self.cancelled;
                cancelled.write().insert(ticket);
                let mut hidden = self.hidden;
                hidden.write().remove(&id);
            }
            UndoAction::ReAddRosterMember {
                roster_id,
                character,
            } => self.add_to_roster(roster_id, character),
            UndoAction::RestoreFavorite { character } => {
                if !self.is_favorite(&character.id) {
                    self.toggle_favorite(character);
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct LibraryProviderProps {
    pub children: Element,
}

#[component]
pub fn LibraryProvider(props: LibraryProviderProps) -> Element {
    let auth = use_context::<Signal<AuthStore>>();
    let api = use_context::<Signal<ApiClient>>();
    let toasts = use_context::<Signal<ToastStore>>();
    let library = Library {
        favorites: crate::util::use_root_signal(HashSet::new),
        favorite_items: crate::util::use_root_signal(Vec::new),
        rosters: crate::util::use_root_signal(Vec::new),
        loaded: crate::util::use_root_signal(|| false),
        hidden: crate::util::use_root_signal(HashSet::new),
        cancelled: crate::util::use_root_signal(HashSet::new),
        next_ticket: crate::util::use_root_signal(|| 0),
        api,
        toasts,
        auth,
    };
    use_context_provider(|| library);

    use_effect(move || {
        let token = auth.read().token.clone();
        if token.is_some() {
            library.reload();
        } else {
            library.clear();
        }
    });

    rsx! {
        {props.children}
    }
}

pub fn use_library() -> Option<Library> {
    try_use_context::<Library>()
}
