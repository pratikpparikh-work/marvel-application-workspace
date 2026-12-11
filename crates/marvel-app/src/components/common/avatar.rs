use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct CharacterAvatarProps {
    pub image_url: Option<String>,
    pub alias: String,
    #[props(default = "md".to_string())]
    pub size: String,
}

pub fn initials(alias: &str) -> String {
    let letters: String = alias
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter_map(|w| w.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .collect::<String>()
        .to_uppercase();
    if letters.is_empty() {
        "?".to_string()
    } else {
        letters
    }
}

pub fn avatar_hue(alias: &str) -> u32 {
    alias
        .bytes()
        .fold(7u32, |acc, b| acc.wrapping_mul(31).wrapping_add(u32::from(b)))
        % 360
}

#[component]
pub fn CharacterAvatar(props: CharacterAvatarProps) -> Element {
    let mut failed = use_signal(|| false);
    let class = format!("character-image avatar-{}", props.size);
    let url = props
        .image_url
        .clone()
        .filter(|u| !u.trim().is_empty() && !*failed.read());

    rsx! {
        div {
            class: "{class}",
            title: "{props.alias}",
            style: "--avatar-hue: {avatar_hue(&props.alias)}",
            if let Some(src) = url {
                img {
                    src: "{src}",
                    alt: "{props.alias}",
                    loading: "lazy",
                    referrerpolicy: "no-referrer",
                    onerror: move |_| failed.set(true),
                }
            } else {
                span { class: "avatar-initials", "{initials(&props.alias)}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn initials_from_alias() {
        assert_eq!(initials("Spider-Man"), "SM");
        assert_eq!(initials("Iron Man"), "IM");
        assert_eq!(initials("Thor"), "T");
        assert_eq!(initials(""), "?");
    }
}
