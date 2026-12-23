<div align="center">

<img src="assets/xstudio-logo.svg" alt="XStudio Logo" width="112" height="112" />

# XStudio

**Visual Website-to-Extension Studio for Windows**
*Built for **xanyme**, **xreader**, **Aniyomi**, **Kuukiyomi**, **Mihon**, **Tsundoku**, and **LNReader**.*

[![GitHub Release](https://img.shields.io/github/v/release/Hyperjoker2511/XStudio?include_prereleases&label=Windows%20.exe&style=for-the-badge&logo=windows&color=6366F1)](https://github.com/Hyperjoker2511/XStudio/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/Hyperjoker2511/XStudio/build.yml?style=for-the-badge&label=CI%20Build)](https://github.com/Hyperjoker2511/XStudio/actions/workflows/build.yml)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?style=for-the-badge&logo=rust)](#architecture)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2%20WebView2-22D3EE?style=for-the-badge&logo=tauri)](#architecture)
[![Low RAM](https://img.shields.io/badge/4GB%20RAM-Eco%20Mode-10B981?style=for-the-badge)](#4-gb-ram-eco-mode)

</div>

---

**XStudio** turns almost any Anime, Manga, or Novel website into a **signed, installable Android `.apk`**, **LNReader `.js` plugin**, **raw Kotlin/Gradle source**, and a **hostable multi-extension repository (`index.min.json` / `plugins.min.json`)** — without needing to write Kotlin boilerplate by hand.

Built to stay fast and responsive even on **low-end 4 GB RAM Windows PCs**.

---

## Highlights

- **Easy 5-Step Wizard (For Beginners)**
  - Paste any website URL, click **Open** to load it inside the built-in **WebView2** browser, complete any verification/login check manually if needed, and click **Sync Cookies**.
  - Click **Auto-Detect** to scan repeating series cards, search forms, pagination links, WordPress/Madara layouts, or Next.js `__NEXT_DATA__` SSR JSON.
  - Use **Click-to-Pick** (`Crosshair`) on **one** title card, synopsis, episode/chapter link, or server — XStudio automatically learns the site pattern across **Popular, Latest, Search, Details, Entries, and Media**.
- **Power Pipeline Mode (For Advanced Users)**
  - Chain **GET / POST / Form / JSON / GraphQL** HTTP requests, **ExtractHtml**, **ExtractJson** (`|` fallback JSONPaths, `{{int:...}}` typed templates), **ExtractScriptJson**, **Transform**, and **HostResolve** stages.
  - Live **Fetch / XHR Network Sniffer** captures API requests, `.m3u8` / `.mp4` / `.mpd` video streams, and `.vtt` / `.srt` / `.ass` subtitles for 1-click import.
- **Cross-Domain Players & External Readers**
  - Captures popups (`window.open`) and cross-domain video embeds or novel chapter hosts right inside the embedded WebView2, plus multi-server `HostResolve` support.
- **Full Repo Output + Built-In Wi-Fi LAN Server**
  - Every build automatically updates `dist/repo/` (`index.min.json`, `plugins.min.json`, `apk/`, `icon/<pkg>.png`, `plugins/`).
  - Click **Serve Wi-Fi Repo** to broadcast `http://<LAN-IP>:8787/index.min.json` over local Wi-Fi and install directly into **xanyme**, **xreader**, **Aniyomi**, **Kuukiyomi**, **Mihon**, or **LNReader** on Android.
- **Export APK or Full Kotlin/Gradle Source**
  - Click **Build & Sign Extension** to compile a release-signed `.apk` (or **Push ADB** over USB), or click **Export Source** to output the standalone Gradle project (`app/`, `stubs/`, icons) for opening in Android Studio.
- **Saved Sites Library**
  - Automatically saves your site blueprints locally so you can manage and rebuild multiple extensions anytime.

---

## Supported Apps & Formats

| Media Type | Target App / App Family | Output Artifact | Repo Index |
| :--- | :--- | :--- | :--- |
| **Anime** | **Aniyomi**, **Kuukiyomi**, **xanyme** forks | Signed Android `.apk` + Kotlin source | `index.min.json` |
| **Manga** | **Mihon**, **Aniyomi**, **Tachiyomi** | Signed Android `.apk` + Kotlin source | `index.min.json` |
| **Novel** | **LNReader**, **Tadami**, **xreader**, **Tsundoku** | `.js` Plugin & Novel `.apk` | `plugins.min.json` / `index.min.json` |

---

## 4 GB RAM Eco Mode

Designed specifically so Windows laptops with **4 GB RAM** can build Android APKs smoothly:
- **Lazy WebView2**: The embedded browser is not created until you click **Open** (and can be unloaded anytime with **Hibernate**).
- **Pre-Build Auto-Hibernate**: With **4GB Eco On**, XStudio automatically closes the embedded browser to free RAM before spawning the Gradle JVM.
- **Tuned Gradle Memory**: Generated Android projects ship with `-Xmx1024m -XX:MaxMetaspaceSize=384m -XX:+UseSerialGC` and `org.gradle.workers.max=2`.

---

## Download & Build

### Windows Releases (`.exe` — Beta)
Download the latest **`XStudio_0.1.0_x64-setup.exe`** installer or standalone **`XStudio.exe`** from the **[GitHub Releases](https://github.com/Hyperjoker2511/XStudio/releases)** page.

> Windows 10/11 includes or auto-bootstraps **Microsoft Edge WebView2 Runtime**. Compiling signed `.apk` extensions requires **JDK 17+** and **Android SDK Build-Tools** (check **SDK Ready / Doctor** inside XStudio).

### Build From Source (Windows)

```powershell
.\build-windows.ps1
```

### CLI Tool (`aniyomi-cli`)

```bash
cargo test --workspace
cargo run -p aniyomi-cli -- doctor
cargo run -p aniyomi-cli -- detect https://example.com
cargo run -p aniyomi-cli -- test blueprint.json
cargo run -p aniyomi-cli -- build blueprint.json --out-dir ./dist
cargo run -p aniyomi-cli -- generate blueprint.json --out ./android-project
cargo run -p aniyomi-cli -- repo list --dir ./dist/repo
```

---

## Architecture

```
xstudio/
├── assets/                 # XStudio SVG logo & icon assets
├── crates/
│   ├── blueprint/          # Blueprint JSON schema, validator, and presets
│   ├── engine/             # Async HTTP/Script/JSON/GraphQL pipeline, HostResolve, Auto-Detector
│   ├── codegen/            # Kotlin extension + offline :stubs + LNReader JS + repo index generators
│   ├── android-builder/    # Toolchain Doctor, icons, apksigner, Gradle runner, ADB, repo packager
│   └── cli/                # Full CLI validator, tester, generator, builder, and repo manager
├── src-tauri/              # Tauri v2 desktop backend, dual WebView2, DOM picker, Wi-Fi repo server
└── ui/                     # React 19 + TypeScript + Tailwind v4 studio UI
```

---

## License

Dual-licensed under **MIT** or **Apache-2.0**.
