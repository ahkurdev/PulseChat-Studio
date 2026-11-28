Bahasa Indonesia version: [readme.id.md](readme.id.md)

<div align="center">
  <img src="public/favicon.svg" alt="PulseChat Studio Logo" width="96" height="96" />
  <h1>PulseChat Studio</h1>
  <p><strong>Multi-Platform Live Chat Overlay & Broadcast Console rebuilt in Rust + Tauri v2</strong></p>
  <p>Authored by <strong>ahkurdev</strong></p>
</div>

---

**PulseChat Studio** is a fast, lightweight desktop app that unifies live chat from **YouTube**, **TikTok**, **Twitch**, and **Kick** into one broadcast control panel and a transparent click-through overlay window (with an integrated **OBS Browser Source Server**).

Built with a modular Rust workspace (`chat-core`, `chat-connectors`, `chat-filter`, `chat-audio`, `chat-obs-server`, `chat-storage`) and a React + TypeScript + Tailwind CSS v3 + Zustand interface.

## Key Features

- **Native Multi-Platform Connectors (Rust Async):**
  - **Twitch** via IRC WebSocket + badge/bits/emote parsing
  - **YouTube Live** via InnerTube scrape mode (no API key) or **YouTube Data API v3**
  - **TikTok Live** via Webcast protobuf decoder (`proto_wire`)
  - **Kick** via Pusher/WebSocket chat & event subscription
  - Built-in **Studio Simulator** for testing chat, gifts, superchats, cheers, themes, and animations offline
- **Always-On-Top Click-Through Overlay & OBS Browser Source:**
  - Transparent overlay window with a click-through lock toggle (`Ctrl+Shift+L`) and Stream Mode (`F9`)
  - Built-in **Axum HTTP/WebSocket** server (default port `3000`, optional auth token & LAN mode) for OBS Browser Source
  - Latest-message anchor sync (`bottom-left`, `bottom-right`, `top-left`, `top-right`) without clipping in small windows
- **15 Studio Themes & Choreographed Side Motion:**
  - `Obsidian`, `Minimal`, `Cyber`, `Editorial`, `Arcade`, `Frost`, `Sakura`, `Matrix`, `Vapor`, `Ink Paper`, `Prestige`, `Esports`, `Pastel`, `Tactical`, `Amethyst`
  - GPU-based horizontal slide in/out animations (`transform` + `opacity`) and `reduceMotion` mode
- **Filter, Rule Engine (`IF -> THEN`) & Audio/TTS:**
  - Duplicate filter, flood protection, banned-word list, hiding links/all-caps/bots, and hidden-user list
  - Visual Rule Builder for donation color highlights, auto-pinning messages to the overlay, sound notifications, and native TTS reading
- **Local Storage & Security:**
  - SQLite chat history & statistics persistence (automatic 30-day retention, JSON/CSV export resistant to formula injection)
  - Secure YouTube API Key storage via Windows Credential Manager (`keyring`)
  - Image/avatar URL sanitization (`https:`) and traversal/CSP protection in Tauri & the OBS server

## Workspace Architecture

```text
.
├── crates/
│   ├── chat-core/        # Message model, EventBus, reconnect backoff, sanitization, AppSettings validation
│   ├── chat-connectors/  # TikTok, YouTube, Twitch, Kick & Simulator connectors
│   ├── chat-filter/      # Spam/duplicate/flood filter & Automation Rule Engine
│   ├── chat-audio/       # Notification chime synthesis & Text-to-Speech queue
│   ├── chat-obs-server/  # Axum HTTP static server & WebSocket stream for OBS
│   └── chat-storage/     # SQLite persistence & Windows Credential Manager secret store
├── src/
│   ├── components/       # ChatMessageCard, PulseChatLogo, SplashScreen, UI controls
│   ├── windows/
│   │   ├── dashboard/    # Command Deck, PlatformDock, VirtualizedChatFeed, LivePreview, Settings, Analytics
│   │   └── overlay/      # Transparent overlay window & OBS bundle view
│   ├── store/            # Zustand studio state & IPC bridge listener
│   └── i18n/             # Indonesian & English support
├── src-tauri/            # Tauri v2 host, system tray, global hotkeys, Win32 overlay lock
└── public/               # Favicon SVG
```

## Development Prerequisites

- **Rust Toolchain** (stable `rustc` & `cargo`)
- **Node.js** `>= 20` & `npm`
- **Tauri v2 Prerequisites** (on Windows: Microsoft Edge WebView2 Runtime & Visual Studio Build Tools C++)

## Running & Building

```bash
#1. Install frontend dependencies
npm install
#2. Run the desktop app in development mode
npm run tauri dev
#3. Build the desktop app (Windows)
npm run tauri build
```

## Testing & Quality Checks

```bash
#Typecheck TypeScript & Vitest unit tests
npm run typecheck
npm test
#Build the frontend production bundle
npm run build
#Test the Rust workspace & strict lint
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Default Shortcuts

| Shortcut | Function |
| --- | --- |
| F9 | Toggle Stream Mode (hide/show overlay) |
| Ctrl+Shift+L | Lock / unlock overlay click-through |
| Ctrl+Shift+C | Clear chat feed & overlay |
| Ctrl+K | Open Command Palette in Dashboard |

## Author & License

- Author: [ahkurdev](https://github.com/ahkurdev)
- License: MIT — see the [LICENSE](LICENSE) file.
