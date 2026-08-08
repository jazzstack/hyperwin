# HyperWin

<img src="public/logo.jpg" width="120" alt="HyperWin logo" align="right" />

A Hyprland-inspired wallpaper and theme switcher for Windows, built with
[Tauri 2](https://tauri.app), React and Rust. Browse and apply wallpapers,
define profiles that switch wallpaper/accent/dark mode together, automate them
by time/app/battery, and pull top wallpapers straight from
[Wallhaven](https://wallhaven.cc).

## Features

- **Wallpapers** — scan local folders, apply with a fit mode, set per-monitor
  wallpapers, and rotate with hotkeys or the tray.
- **Profiles** — bundle a wallpaper (or per-monitor set), accent color and dark
  mode into a named profile and apply them as one unit.
- **Automation** — rule triggers: time of day, foreground app, or battery level,
  each with cooldown.
- **Explore (Wallhaven)** — top wallpapers with filters (time range, resolution,
  query, dominant color), one-click apply/download, and optional accent-color
  sync extracted from the wallpaper. API-key aware and rate-limit safe with
  smart caching and next-page prefetch.
- **Enhanced renderer** — animated wallpapers (video/GIF) and transition
  effects (fade, crossfade, slide, zoom, wipe, instant) in a borderless window.
- **Dynamic accents** — extracts a palette from the wallpaper and syncs the
  Windows accent color.
- **System integration** — system tray menu, global hotkeys, start-on-login,
  dark mode, single instance, and a small CLI.
- **Theming** — Gruvbox-inspired dark UI built with Tailwind CSS v4.

## Tech stack

- Frontend: React 18, TypeScript, Vite 6, Tailwind CSS v4, Zustand, lucide-react
- Backend: Rust, Tauri 2, reqwest, image, notify, chrono, windows-sys

## Requirements

- Windows 10/11 (uses the Win32 wallpaper, DWM and registry APIs)
- [Node.js](https://nodejs.org) 18+
- [Rust](https://rustup.rs) stable (MSVC or GNU toolchain)
- [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (C++ workload) — required by Tauri

## Getting started

```bash
npm install
npm run tauri dev
```

The dev server runs on `http://localhost:1420` with hot-reload for the frontend;
Rust changes trigger a rebuild and app restart.

## Building

```bash
npm run build        # typecheck + production frontend build
npm run tauri build  # bundle the release installer
```

Rust tests (no live app needed):

```bash
cd src-tauri && cargo test
```

## Usage

- **Wallpapers** — add folders, scan, then click a wallpaper to apply it. The
  per-monitor dialog assigns different images to each display.
- **Explore** — hit "Apply" on a Wallhaven wallpaper to download and set it in
  one step. Toggle "Sync accent" to also recolor Windows from the wallpaper.
- **Profiles** — create a profile with wallpaper + accent + dark mode, then
  apply it from the sidebar, tray, or an automation rule.
- **Automation** — enable automation, add rules (time / app focus / battery),
  and the matching profile is applied automatically.
- **Settings** — optional Wallhaven API key (enables sketchy content and a
  higher 45 req/min limit; the free tier is 30 req/min). Also: enhanced
  renderer, transitions, start-on-login, close-to-tray.

### Fit modes

`fill`, `fit` (contain), `stretch`, `center`, `tile`, `span` (virtual desktop).

### Hotkeys

| Action            | Default      |
| ----------------- | ------------ |
| Next wallpaper    | `Ctrl+Alt+Right` |
| Previous wallpaper| `Ctrl+Alt+Left`  |
| Cycle profile     | `Ctrl+Alt+P`     |
| Toggle automation | `Ctrl+Alt+U`     |

### CLI

```
hyperwin.exe next|--next               next wallpaper
hyperwin.exe prev|--prev               previous wallpaper
hyperwin.exe cycle|--next-profile      cycle to the next profile
hyperwin.exe --profile <name|id>       apply a profile
hyperwin.exe --toggle-automation       toggle automation
hyperwin.exe --apply-accent <hex>      set the Windows accent color
hyperwin.exe --dark / --light          set dark/light mode
hyperwin.exe --enhanced / --native     enable/disable the enhanced renderer
hyperwin.exe --status                  print JSON status
hyperwin.exe --quit                    quit the running instance
```

## Configuration

- Config: `%APPDATA%\hyperwin\config.json`
- Wallpapers: `%APPDATA%\hyperwin\wallpapers\` (Wallhaven downloads land in
  `...\Wallhaven\`)
- Cached Wallhaven results: `%APPDATA%\hyperwin\wallhaven_last.json`

## Project layout

```
src/                  React frontend (components, services, store)
  components/         UI screens: Wallpapers, Explore, Profiles, Automation, Hotkeys, Settings
  services/wallhaven.ts   Wallhaven API client (frontend)
src-tauri/src/        Rust backend
  commands.rs         Tauri command handlers
  wallpaper.rs        scanning, compositing, color extraction
  system.rs           Win32 integration (wallpaper, accent, dark mode)
  renderer.rs         enhanced animated-wallpaper window
  wallhaven.rs        Wallhaven API client with throttling + caching
  automation.rs       rule engine
  hotkeys.rs          global hotkeys
```

## Acknowledgments

- [Wallhaven](https://wallhaven.cc) for the wallpaper API
- [Tauri](https://tauri.app), [Tailwind CSS](https://tailwindcss.com),
  [Zustand](https://zustand.docs.pmnd.rs), and the Rust ecosystem
