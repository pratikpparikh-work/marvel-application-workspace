use dioxus::prelude::*;

const THEME_STORAGE_KEY: &str = "marvel_theme_mode";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::System => "system",
        }
    }

    pub fn resolve(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::System => {
                if Self::system_is_dark() {
                    "dark"
                } else {
                    "light"
                }
            }
        }
    }

    fn system_is_dark() -> bool {
        false
    }

    pub fn apply(&self) {
        let theme_str = self.as_str();
        if theme_str == "system" {
            document::eval(
                "var t = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'; \
                 document.documentElement.setAttribute('data-theme', t);",
            );
        } else {
            document::eval(&format!(
                "document.documentElement.setAttribute('data-theme', '{}');",
                theme_str
            ));
        }
    }

    pub fn save(&self) {
        document::eval(&format!(
            "try {{ localStorage.setItem('{}', '{}'); }} catch (e) {{}}",
            THEME_STORAGE_KEY,
            self.as_str()
        ));
    }

    pub fn load() -> Self {
        ThemeMode::Dark
    }

    pub fn next(&self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::System,
            ThemeMode::System => ThemeMode::Dark,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
            ThemeMode::System => "System",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UIStore {
    pub sidebar_open: bool,
    pub theme: ThemeMode,
    pub palette_open: bool,
    pub shortcuts_open: bool,
}

impl UIStore {
    pub fn set_theme(&mut self, theme: ThemeMode) {
        self.theme = theme;
        theme.save();
        theme.apply();
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct UIStoreProviderProps {
    pub children: Element,
}

#[component]
pub fn UIStoreProvider(props: UIStoreProviderProps) -> Element {
    let ui_store = crate::util::use_root_signal(|| {
        let theme = ThemeMode::load();
        theme.apply();
        UIStore {
            sidebar_open: false,
            theme,
            palette_open: false,
            shortcuts_open: false,
        }
    });
    provide_context(ui_store);

    use_effect(move || {
        let mut ui = ui_store;
        spawn(async move {
            let eval = document::eval(&format!(
                "try {{ return localStorage.getItem('{}'); }} catch (e) {{ return null; }}",
                THEME_STORAGE_KEY
            ));
            if let Ok(result) = eval.join::<Option<String>>().await {
                let theme = match result.as_deref() {
                    Some("dark") => ThemeMode::Dark,
                    Some("light") => ThemeMode::Light,
                    Some("system") => ThemeMode::System,
                    _ => ThemeMode::Dark,
                };
                theme.apply();
                ui.write().theme = theme;
            }
        });
    });

    rsx! {
        {props.children}
    }
}

pub fn use_ui() -> Option<Signal<UIStore>> {
    try_use_context::<Signal<UIStore>>()
}
