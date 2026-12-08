# ADR-0008: Use Dioxus for Frontend

## Status

Accepted

## Context

The application needs a frontend framework that:
- Is written in Rust (shared language with backend)
- Supports both web (WASM) and desktop targets
- Has component-based architecture
- Integrates with the backend API via HTTP
- Supports client-side routing

## Decision

We will use **Dioxus 0.8.0-alpha.4** as the frontend framework, targeting both web (WASM) and desktop platforms.

### Key Features Used

- **Component system**: `#[component]` macro for building UI components
- **RSX**: JSX-like syntax for declarative UI (`rsx! { ... }`)
- **State management**: `use_signal` for reactive state, context API for global state
- **Routing**: `dioxus-router` for client-side routing
- **Effects**: `use_effect` for side effects (API calls)
- **Async**: `spawn` for async operations (API calls)
- **Assets**: `manganis` `asset!` macro for compile-time asset bundling

### Platform Targets

| Feature | Default | Description |
|---------|---------|-------------|
| `web` | Yes | Web SSR/fullstack platform |
| `desktop` | No | Desktop platform (tauri-based) |
| `ssr` | No | Server-side rendering |

### Architecture

```
marvel-app/
├── app.rs          # Root component, routes, CSS inclusion
├── main.rs         # Entry point (desktop/web conditional)
├── api/            # API client (reqwest) + types
├── components/     # UI components (common, layout, character, team, etc.)
├── hooks/          # Custom hooks (use_auth, use_api_client, use_characters, etc.)
├── stores/         # Global state (AuthStore, UIStore)
└── routes.rs       # Route path constants
```

### State Management

- **AuthStore**: Stores authentication state (token, user info)
- **UIStore**: Stores UI state (sidebar open, theme)
- **ApiClient**: HTTP client with PQC token support
- **ToastStore**: Toast notification system

### CSS Inclusion

CSS is included via `document::Link` with the `manganis` `asset!` macro:

```rust
rsx! {
    document::Link {
        href: asset!("/assets/css/main.css"),
        rel: "stylesheet",
    }
    // ... rest of app
}
```

For desktop, CSS is also injected via `with_custom_head` in `main.rs`.

## Consequences

- **Pros**:
  - Single language (Rust) for frontend and backend
  - Shared types between frontend and backend (DTOs)
  - Write once, run on web and desktop
  - Great developer experience with hot reloading
  - Compile-time asset bundling

- **Cons**:
  - Smaller ecosystem compared to React/Vue
  - WASM bundle size can be large
  - Desktop app is essentially a webview wrapper
  - Less mature than established web frameworks

## Alternatives Considered

- **Yew**: Also Rust-to-WASM, but no desktop target
- **Leptos**: Excellent Rust framework, but newer and smaller ecosystem
- **React/Vue + Rust API**: More mature frontend ecosystem, but requires two languages
- **Sycamore**: Fine-grained reactivity, but smaller community
