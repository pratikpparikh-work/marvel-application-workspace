use dioxus::prelude::*;
use dioxus_router::root_router;

use crate::app::Route;
use crate::calendar::{CalendarParams, CalendarView, RawParams};
use crate::components::calendar::{calendar_route, default_calendar_route};
use crate::components::layout::palette::CommandPalette;
use crate::components::layout::shortcuts::ShortcutsHelp;
use crate::components::layout::{Footer, Header};
use crate::stores::ui_store::use_ui;

const KEY_SCRIPT: &str = r#"
const prev = window.__marvelKeyHandler;
if (prev) { document.removeEventListener('keydown', prev, true); }
let gPending = 0;
const handler = (e) => {
  const t = e.target;
  const typing = t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
  const k = e.key;
  if ((e.metaKey || e.ctrlKey) && (k === 'k' || k === 'K')) { e.preventDefault(); dioxus.send('palette'); return; }
  if (k === 'Escape') { dioxus.send('escape'); return; }
  if (typing || e.metaKey || e.ctrlKey || e.altKey) { return; }
  if (k === '/') { e.preventDefault(); dioxus.send('palette'); return; }
  if (k === '?') { e.preventDefault(); dioxus.send('help'); return; }
  const now = Date.now();
  if (gPending && now - gPending < 1200 && 'ctpfrl'.includes(k)) { gPending = 0; dioxus.send('go:' + k); return; }
  gPending = (k === 'g') ? now : 0;
  if (k === 't' || k === 'v' || k === 'ArrowLeft' || k === 'ArrowRight' || (k >= '1' && k <= '6')) {
    if (window.location.pathname.startsWith('/calendar')) { e.preventDefault(); dioxus.send('cal:' + k); }
  }
};
window.__marvelKeyHandler = handler;
document.addEventListener('keydown', handler, true);
"#;

#[component]
pub fn MainLayout() -> Element {
    let ui = use_ui();

    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(KEY_SCRIPT);
            while let Ok(msg) = eval.recv::<String>().await {
                let Some(mut ui) = ui else {
                    continue;
                };
                match msg.as_str() {
                    "palette" => {
                        let mut w = ui.write();
                        w.shortcuts_open = false;
                        w.palette_open = true;
                    }
                    "help" => {
                        let mut w = ui.write();
                        w.palette_open = false;
                        w.shortcuts_open = true;
                    }
                    "escape" => {
                        let open = {
                            let r = ui.peek();
                            r.palette_open || r.shortcuts_open
                        };
                        if open {
                            let mut w = ui.write();
                            w.palette_open = false;
                            w.shortcuts_open = false;
                        }
                    }
                    other if other.starts_with("cal:") => {
                        let key = other.trim_start_matches("cal:");
                        let Some(router) = root_router() else {
                            continue;
                        };
                        if let Route::CalendarPage {
                            view,
                            date,
                            start,
                            end,
                            tab,
                            variants,
                            character,
                        } = router.current::<Route>()
                        {
                            let raw = RawParams {
                                view,
                                date,
                                start,
                                end,
                                tab,
                                variants,
                                character,
                            };
                            let today = crate::calendar::today();
                            let (params, _) = CalendarParams::from_raw(&raw, today);
                            if let Some(next) = params.apply_key(key, today) {
                                let _ = router.push(calendar_route(&next));
                            }
                        }
                    }
                    other => {
                        let route = match other {
                            "go:c" => Route::CharacterList {},
                            "go:t" => Route::TeamList {},
                            "go:p" => Route::PowerList {},
                            "go:f" => Route::FavoriteList {},
                            "go:r" => Route::RosterList {},
                            "go:l" => default_calendar_route(CalendarView::Week),
                            _ => continue,
                        };
                        if let Some(r) = root_router() {
                            let _ = r.push(route);
                        }
                    }
                }
            }
        });
    });

    let palette_open = ui.map(|u| u.read().palette_open).unwrap_or(false);
    let shortcuts_open = ui.map(|u| u.read().shortcuts_open).unwrap_or(false);

    rsx! {
        div {
            class: "app-shell",
            Header {}
            main {
                class: "main",
                Outlet::<Route> {}
            }
            Footer {}
        }
        if palette_open {
            CommandPalette {}
        }
        if shortcuts_open {
            ShortcutsHelp {}
        }
    }
}
