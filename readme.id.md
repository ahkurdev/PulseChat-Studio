Versi bahasa Inggris: [README.md](README.md)

<div align="center">
  <img src="public/favicon.svg" alt="PulseChat Studio Logo" width="96" height="96" />
  <h1>PulseChat Studio</h1>
  <p><strong>Multi-Platform Live Chat Overlay & Broadcast Console rebuilt in Rust + Tauri v2</strong></p>
  <p>Authored by <strong>ahkurdev</strong></p>
</div>

---

**PulseChat Studio** adalah aplikasi desktop ringkas berkecepatan tinggi untuk menyatukan live chat **YouTube**, **TikTok**, **Twitch**, dan **Kick** ke dalam satu panel kontrol broadcast dan jendela overlay transparan click-through (serta **OBS Browser Source Server** terintegrasi).

Dibangun dengan workspace Rust modular (`chat-core`, `chat-connectors`, `chat-filter`, `chat-audio`, `chat-obs-server`, `chat-storage`) dan antarmuka React + TypeScript + Tailwind CSS v3 + Zustand.

## Fitur Utama

- **Konektor Multi-Platform Native (Rust Async):**
  - **Twitch** via IRC WebSocket + badge/bits/emote parsing
  - **YouTube Live** via mode InnerTube scrape (tanpa API key) atau **YouTube Data API v3**
  - **TikTok Live** via Webcast protobuf decoder (`proto_wire`)
  - **Kick** via Pusher/WebSocket chat & event subscription
  - **Studio Simulator** bawaan untuk menguji chat, gift, superchat, cheers, tema, dan animasi secara offline
- **Always-On-Top Click-Through Overlay & OBS Browser Source:**
  - Jendela overlay transparan dengan toggle kunci klik tembus (`Ctrl+Shift+L`) dan Stream Mode (`F9`)
  - Server **Axum HTTP/WebSocket** bawaan (default port `3000`, opsional auth token & mode LAN) untuk OBS Browser Source
  - Sinkronisasi anchor pesan terbaru (`bottom-left`, `bottom-right`, `top-left`, `top-right`) tanpa terpotong di ukuran jendela kecil
- **15 Tema Studio & Choreographed Side Motion:**
  - `Obsidian`, `Minimal`, `Cyber`, `Editorial`, `Arcade`, `Frost`, `Sakura`, `Matrix`, `Vapor`, `Ink Paper`, `Prestige`, `Esports`, `Pastel`, `Tactical`, `Amethyst`
  - Animasi masuk/keluar geser horizontal berbasis GPU (`transform` + `opacity`) dan mode `reduceMotion`
- **Filter, Rule Engine (`IF -> THEN`) & Audio/TTS:**
  - Filter duplikat, proteksi flood, daftar kata terlarang, sembunyikan link/all-caps/bot, serta daftar user tersembunyi
  - Visual Rule Builder untuk highlight warna donasi, auto-pin pesan ke overlay, notifikasi suara, dan pembacaan TTS native
- **Penyimpanan Lokal & Keamanan:**
  - Persistensi histori & statistik chat SQLite (retensi otomatis 30 hari, ekspor JSON/CSV tahan formula injection)
  - Penyimpanan YouTube API Key aman melalui Windows Credential Manager (`keyring`)
  - Sanitasi URL gambar/avatar `https:` dan proteksi traversal/CSP di Tauri & OBS server

## Arsitektur Workspace

```text
.
├── crates/
│   ├── chat-core/        # Model pesan, EventBus, reconnect backoff, sanitasi, validasi AppSettings
│   ├── chat-connectors/  # Konektor TikTok, YouTube, Twitch, Kick & Simulator
│   ├── chat-filter/      # Filter spam/duplikat/flood & Automation Rule Engine
│   ├── chat-audio/       # Sintesis chime notifikasi & antrean Text-to-Speech
│   ├── chat-obs-server/  # Axum HTTP static server & WebSocket stream untuk OBS
│   └── chat-storage/     # SQLite persistence & Windows Credential Manager secret store
├── src/
│   ├── components/       # ChatMessageCard, PulseChatLogo, SplashScreen, kontrol UI
│   ├── windows/
│   │   ├── dashboard/    # Command Deck, PlatformDock, VirtualizedChatFeed, LivePreview, Settings, Analytics
│   │   └── overlay/      # Jendela overlay transparan & OBS bundle view
│   ├── store/            # Zustand studio state & IPC bridge listener
│   └── i18n/             # Dukungan Bahasa Indonesia & English
├── src-tauri/            # Host Tauri v2, system tray, global hotkeys, Win32 overlay lock
└── public/               # Favicon SVG
```

## Prasyarat Pengembangan

- **Rust Toolchain** (stable `rustc` & `cargo`)
- **Node.js** `>= 20` & `npm`
- **Tauri v2 Prerequisites** (pada Windows: Microsoft Edge WebView2 Runtime & Visual Studio Build Tools C++)

## Menjalankan & Membuild

```bash
#1. Install dependensi frontend
npm install
#2. Jalankan aplikasi desktop dalam mode development
npm run tauri dev
#3. Build aplikasi desktop (Windows)
npm run tauri build
```

## Pengujian & Pemeriksaan Kualitas

```bash
#Typecheck TypeScript & unit test Vitest
npm run typecheck
npm test
#Build production bundle frontend
npm run build
#Test Rust workspace & lint ketat
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## Shortcut Default

| Shortcut | Fungsi |
| --- | --- |
| F9 | Toggle Stream Mode (sembunyikan/tampilkan overlay) |
| Ctrl+Shift+L | Kunci / buka kunci klik-tembus overlay |
| Ctrl+Shift+C | Bersihkan feed chat & overlay |
| Ctrl+K | Buka Command Palette di Dashboard |

## Author & Lisensi

- Author: [ahkurdev](https://github.com/ahkurdev)
- Lisensi: MIT — lihat file [LICENSE](LICENSE).
