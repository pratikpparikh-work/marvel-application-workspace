use dioxus::prelude::*;

use crate::api::types::CharacterSummary;
use crate::stores::library_store::use_library;

#[derive(Props, Clone, PartialEq)]
pub struct FavoriteButtonProps {
    pub character: CharacterSummary,
    #[props(default = false)]
    pub with_label: bool,
}

#[component]
pub fn FavoriteButton(props: FavoriteButtonProps) -> Element {
    let Some(library) = use_library() else {
        return rsx! {};
    };
    let is_favorite = library.is_favorite(&props.character.id);
    let character = props.character.clone();
    let label = if is_favorite {
        "Remove from favorites"
    } else {
        "Add to favorites"
    };
    let class = if props.with_label {
        "btn btn-secondary fav-btn"
    } else {
        "icon-btn fav-btn"
    };
    let active = if is_favorite { "is-active" } else { "" };

    rsx! {
        button {
            class: "{class} {active}",
            title: "{label}",
            aria_label: "{label}",
            aria_pressed: "{is_favorite}",
            onclick: move |e: MouseEvent| {
                e.stop_propagation();
                library.toggle_favorite(character.clone());
            },
            span { class: "fav-icon", if is_favorite { "♥" } else { "♡" } }
            if props.with_label {
                span { if is_favorite { "Favorited" } else { "Favorite" } }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct RosterPickerProps {
    pub character: CharacterSummary,
    #[props(default = false)]
    pub with_label: bool,
}

#[component]
pub fn RosterPicker(props: RosterPickerProps) -> Element {
    let Some(library) = use_library() else {
        return rsx! {};
    };
    let mut open = use_signal(|| false);
    let mut new_name = use_signal(String::new);
    let character = props.character.clone();
    let rosters: Vec<_> = library
        .rosters
        .read()
        .iter()
        .filter(|r| !library.is_hidden(&r.id))
        .cloned()
        .collect();
    let member_count = rosters
        .iter()
        .filter(|r| r.characters.iter().any(|c| c.id == character.id))
        .count();

    let trigger_class = if props.with_label {
        "btn btn-secondary"
    } else {
        "icon-btn"
    };
    let in_any = if member_count > 0 { "is-active" } else { "" };
    let is_open = *open.read();

    let create_character = character.clone();
    let mut create = move || {
        let name = new_name.read().trim().to_string();
        if name.is_empty() {
            return;
        }
        library.create_roster(name, Some(create_character.clone()));
        new_name.set(String::new());
        open.set(false);
    };

    rsx! {
        div {
            class: if is_open { "picker is-open" } else { "picker" },
            onclick: move |e: MouseEvent| e.stop_propagation(),
            button {
                class: "{trigger_class} {in_any}",
                title: "Add to roster",
                aria_label: "Add {character.alias} to a roster",
                aria_expanded: "{is_open}",
                onclick: move |e: MouseEvent| {
                    e.stop_propagation();
                    open.toggle();
                },
                span { class: "plus-icon", "+" }
                if props.with_label {
                    span { "Add to roster" }
                }
            }
            if is_open {
                div {
                    class: "picker-backdrop",
                    onclick: move |e: MouseEvent| {
                        e.stop_propagation();
                        open.set(false);
                    },
                }
                div {
                    class: "picker-menu",
                    role: "menu",
                    p { class: "picker-title", "Add {character.alias} to…" }
                    if rosters.is_empty() {
                        p { class: "picker-empty", "No rosters yet. Name your first one below." }
                    }
                    ul {
                        class: "picker-list",
                        for roster in rosters {
                            {
                                let is_member = roster.characters.iter().any(|c| c.id == character.id);
                                let rid = roster.id.clone();
                                let ch = character.clone();
                                let pending = roster.id.starts_with("pending-");
                                rsx! {
                                    li {
                                        key: "{roster.id}",
                                        button {
                                            class: if is_member { "picker-item is-member" } else { "picker-item" },
                                            role: "menuitemcheckbox",
                                            aria_checked: "{is_member}",
                                            disabled: pending,
                                            onclick: move |e: MouseEvent| {
                                                e.stop_propagation();
                                                if is_member {
                                                    library.remove_from_roster(rid.clone(), ch.clone());
                                                } else {
                                                    library.add_to_roster(rid.clone(), ch.clone());
                                                }
                                            },
                                            span { class: "picker-check", if is_member { "✓" } else { "" } }
                                            span { class: "picker-name", "{roster.name}" }
                                            span { class: "picker-count", "{roster.characters.len()}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    form {
                        class: "picker-new",
                        onsubmit: move |e: FormEvent| {
                            e.prevent_default();
                            create();
                        },
                        input {
                            class: "form-input",
                            placeholder: "New roster name",
                            value: "{new_name}",
                            oninput: move |e| new_name.set(e.value()),
                            onkeydown: move |e: KeyboardEvent| {
                                if e.key().to_string() == "Escape" {
                                    open.set(false);
                                }
                            },
                        }
                        button { class: "btn btn-primary btn-sm", r#type: "submit", "Create" }
                    }
                }
            }
        }
    }
}
