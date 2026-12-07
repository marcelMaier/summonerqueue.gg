<p align="center">
  <img src="./docs/icon.png" alt="SummonerQueue Logo" width="88" />
</p>

<h1 align="center">SummonerQueue</h1>

> **Need to grab a drink, hit the bathroom, step out for a quick smoke, or just leave your desk for a minute — while your friends are already annoyed waiting for you to queue up?**  
> With **SummonerQueue**, that's no longer a problem. Control your entire League of Legends pre-game flow comfortably from your phone over your local Wi-Fi: accept the ready check, create lobbies, invite friends, ban & lock in your champion, swap ARAM bench picks, and set your spells & runes. **100% local, open-source — no accounts, no cloud, no artificial limits.**

<p align="center">
  <a href="https://github.com/marcelMaier/summonerqueue.gg/releases/latest"><img src="https://img.shields.io/github/v/release/marcelMaier/summonerqueue.gg?style=flat-square&color=0AC8B9&label=Download" alt="Latest Release" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-AGPL_v3-C8AA6E.svg?style=flat-square" alt="License: AGPL v3" /></a>
  <img src="https://img.shields.io/badge/Desktop-Rust_%2B_egui-091428.svg?style=flat-square" alt="Desktop: Rust + egui" />
  <img src="https://img.shields.io/badge/Mobile-React_PWA-091428.svg?style=flat-square" alt="Mobile: React PWA" />
</p>

<p align="center">
  <img src="./docs/preview.svg" alt="SummonerQueue Desktop & Mobile Preview (Demo Data)" width="100%" />
</p>

---

## Why SummonerQueue?

Many League of Legends mobile companion apps put daily limits or paywalls on features that run entirely on your own PC via the local League Client Update (LCU) API. **SummonerQueue** is a lightweight, free, open-source alternative:

* **Tiny native Rust desktop client (`egui`):** No Electron or WebView overhead, minimal RAM & CPU footprint, lives quietly in your **Windows System Tray**.
* **Embedded Mobile PWA:** The desktop client serves the Hextech-styled mobile web app directly over your LAN — no app store required, no mixed-content issues, zero server costs.
* **Smart LAN detection + mDNS:** Automatically ignores virtual VPN adapters (e.g. Radmin, Hamachi, WSL) to pick your real Wi-Fi/Ethernet IP, with optional `summonerqueue.local` mDNS support.
* **Built-in Mock Mode:** Test the complete draft flow (Lobby → Queue → Ready Check → Ban → Pick) without starting a real match.
* **Optional GitHub Auto-Updater:** Checks GitHub Releases for newer versions and lets you update in-place with one click (can be disabled anytime via the **Auto-Update** toggle; uses clean binary replacement with no shell scripts).

---

## Quick Start (Windows)

1. Download **`SummonerQueue-vX.X.X-windows-setup.exe`** (Windows Installer with Start Menu, Windows Search & optional Autostart — no admin rights needed) or the portable `.exe` from **[GitHub Releases](https://github.com/marcelMaier/summonerqueue.gg/releases/latest)**.
2. Launch SummonerQueue.
   * If Windows Firewall prompts on first launch, allow access on **Private networks** (port `7420`).
3. Scan the **QR code** with your phone on the same Wi-Fi network (your pairing PIN is saved automatically, so you only pair once!).
4. **System Tray & Settings (`⚙`):**
   * **Left-click** the Hextech tray icon to show/hide the window; **right-click → Quit** to exit.
   * Click the **Gear icon (`⚙`)** to change language (**English, Deutsch, Français, Español**), toggle **Start with Windows**, switch network adapters, or enable **Mock Mode**.

---

## Features

* **Supported Queues:** Normal Draft Pick (`400`), Ranked Solo/Duo (`420`), Ranked Flex (`440`), **ARAM (`450`)**, and **ARAM: Mayhem (`2400`)**
* **Lobby:** Create lobby, select primary & secondary roles (with official Riot role icons & clean Fill handling), invite online friends, start/cancel matchmaking
* **Ready Check:** Manually accept or decline with live countdown + **Screen Wake Lock** so your phone screen stays awake while waiting
* **Champion Select (Draft & ARAM):** Ally & enemy picks/bans, live timer, champion search with Data Dragon icons, hover/ban/lock-in, **ARAM Bench Swap & Rerolls**, summoner spells (incl. Mark/Snowball), **Riot Client Recommended Rune Pages**, and saved rune pages with official rune icons

---

## Project Structure

```text
summonerqueue.gg/
├── README.md                 # Project overview & quick start
├── LICENSE                   # GNU AGPLv3
├── protocol.md               # WebSocket protocol between desktop & mobile
├── desktop/                  # Rust desktop client (LCU bridge, Axum server, mDNS, tray, egui UI)
├── mobile/                   # Mobile PWA (React, TypeScript, Vite, Tailwind)
├── website/                  # Static landing page (GitHub Pages)
└── .github/workflows/        # GitHub Actions (Windows release builds & GitHub Pages deploy)
```

---

## Building from Source

### Prerequisites
* [Rust](https://rustup.rs/) (1.80+) + Visual Studio C++ Build Tools (Windows)
* [Node.js](https://nodejs.org/) (20+)

### 1. Build the Mobile PWA (embedded into the Rust binary)
```bash
cd mobile
npm install
npm run build
```

### 2. Run or build the Rust Desktop Client
```bash
cd desktop
cargo run               # Debug mode (with console logs)
cargo build --release   # Optimized portable .exe (no console window)
```

---

## Disclaimer & Riot Games Terms of Service

> **Use at your own risk.** SummonerQueue communicates locally with the League Client Update (LCU) API on your own PC — the same local interface used by other pre-game companion tools — and **never touches game memory or anything in-game**.
>
> **No automation:** Every single action (accepting ready checks, banning, picking, swapping spells/runes) requires a **manual 1:1 tap** from you on your phone. There is intentionally no Auto-Accept, Auto-Ban, or Auto-Pick.
>
> However, the LCU API is not officially documented or endorsed by Riot Games, so please use SummonerQueue at your own discretion.

---

## License & Legal Notice

Licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)** — see [LICENSE](./LICENSE).

> *SummonerQueue isn't endorsed by Riot Games and doesn't reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games, and all associated properties are trademarks or registered trademarks of Riot Games, Inc.*
