<p align="center">
  <a href="https://softwarebrotherhood.github.io/reforma/">
    <img src="website/assets/og-card.png" alt="Reforma — Free 100% Local Offline File Converter for Windows, macOS & Linux" width="100%" />
  </a>
</p>

# Reforma — Free 100% Offline File Converter (Windows · macOS · Linux)

**Reforma** is a free, MIT open-source, **100% local offline file converter** built by **SoftwareBrotherHood** using **Rust & Tauri v2** (~8 MB installer). It is a privacy-first desktop alternative to online cloud converters (such as CloudConvert, iLovePDF, and Smallpdf) that converts **images, SVGs, PDFs, Office/Markdown documents, EPUB e-books, subtitles (SRT/VTT/ASS), ZIP/CBZ archives, and CSV/XLSX/JSON/YAML/TOML spreadsheets** strictly on your device—with **zero cloud uploads**, **zero telemetry**, **native OS right-click context menus**, and a **JSON CLI for AI agents**.

<p align="left">
  <a href="https://softwarebrotherhood.github.io/reforma/"><img src="https://img.shields.io/badge/Official%20Website-reforma-0067C0?style=for-the-badge" alt="Official Website"></a>
  <a href="https://ko-fi.com/softwarebrotherhood"><img src="https://img.shields.io/badge/Donate%20on%20Ko--fi-Support%20SoftwareBrotherHood-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Donate on Ko-fi"></a>
  <a href="https://github.com/softwarebrotherhood/reforma/stargazers"><img src="https://img.shields.io/badge/Give%205%20Stars-GitHub-181717?style=flat-square&logo=github" alt="Star on GitHub"></a>
  <a href="https://github.com/softwarebrotherhood/reforma/actions/workflows/ci.yml"><img src="https://github.com/softwarebrotherhood/reforma/actions/workflows/ci.yml/badge.svg" alt="CI Status"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-0067C0?style=flat-square" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-007AFF?style=flat-square" alt="Cross-Platform">
  <img src="https://img.shields.io/badge/Privacy-100%25%20Offline%20%E2%80%A2%20Zero%20Telemetry-107C10?style=flat-square" alt="100% Offline">
</p>

> **Machine-Readable AI / LLM Documentation:** [`llms.txt`](https://softwarebrotherhood.github.io/reforma/llms.txt) · [`llms-full.txt`](https://softwarebrotherhood.github.io/reforma/llms-full.txt)

---

## Why Choose Reforma?

- **100% Local & Private:** Convert sensitive invoices, contracts, spreadsheets, e-books, and personal photos on your own CPU. Strips EXIF/GPS camera metadata by default, offers safe **Replace Original via Recycle Bin / Trash**, and makes zero network requests.
- **Native OS Design Language (Not a Generic Web Wrapper):** Automatically renders **Microsoft Fluent 2** on Windows 11, **Apple HIG** on macOS, and **GNOME Adwaita** on Linux—synced with your native Light/Dark window titlebar.
- **Tiny ~8 MB Footprint with Two-Tier Engines:**
  - **Tier 1 (Zero External Dependencies, Compiled in Rust):** Raster Images, SVG (with system fonts), Multi-size ICO, Binary-Search **Target-Size Image Shrink** (*fit under 250 KB / 2 MB / 8 MB Discord / 16 MB WhatsApp / custom KB*), Pure-Rust PDF rasterizer (`hayro`), PDF Merge/Split/Extract, Markdown/HTML/TXT/DOCX, **EPUB 3.0 E-books**, **SRT/VTT/ASS Subtitles**, **ZIP/CBZ Archives**, and **CSV/JSON/YAML/TOML/XLSX**.
  - **Tier 2 (Auto-Detected Local Power Engines):** Auto-detects local **Pandoc**, **LibreOffice** (short-path ASCII staging hardened for Windows), and **Poppler** without bloating the installer to 400 MB.
- **Native OS Right-Click Context Menus (Zero Admin / Root Required):**
  - **Windows 10 & 11:** Tailored `HKCU` cascading submenus per file type + 180ms multi-file selection batching.
  - **macOS:** Native Finder Quick Action `.workflow` bundles in `~/Library/Services`.
  - **Linux:** User-space integration for KDE Dolphin, GNOME Nautilus, Cinnamon Nemo, and XFCE Thunar.
- **Quick Reforma Flyout + System Tray:** Press `Ctrl+Alt+R` (`Cmd+Option+R` on macOS) or click the tray icon—press `Tab` inside to flip between **Convert** formats (`1–9`) and **Quick Tools**.
- **Built for Power Users & AI Agents:**
  - Remembers your preferred target format per source extension & last output directory.
  - Reorder queued files (`Alt+↑` / `Alt+↓`) before merging images or PDFs, preview outputs inline, and browse Recent History.
  - **True Portable Mode:** Place an empty `reforma.portable` file next to the executable.
  - **JSON CLI + 1-Click AI Agent Skill Installer:** Connect Reforma directly to Claude Code, OpenAI Codex, Cursor, or Google Antigravity.

---

## Reforma vs. Online Cloud Converters

| Criterion | Reforma (SoftwareBrotherHood) | Cloud Converters (CloudConvert / iLovePDF / Smallpdf) | Heavy Electron Converters |
| :--- | :--- | :--- | :--- |
| **File Privacy** | **100% local CPU · Zero uploads** | Files uploaded to third-party servers | Local |
| **Offline Support** | **Full offline** | Requires internet | Offline |
| **Installer Size** | **~8 MB** (Rust + Tauri v2) | Browser tab | 150–400 MB (Chromium) |
| **Quotas & File Limits** | **Unlimited** | Strict free-tier caps & paywalls | Unlimited |
| **OS Right-Click Menus** | **Windows, macOS & Linux + Tray** | None | Rarely cross-platform |
| **AI Agent & CLI** | **Built-in `--json` CLI + 1-click Skill** | Paid API credits | Usually GUI-only |
| **Price & License** | **Free Forever (MIT Open Source)** | Freemium / Subscriptions | Varies |

---

## Supported Formats Matrix

| Category | Inputs | Outputs | Engine Tier |
| :--- | :--- | :--- | :--- |
| **Raster Images** | `PNG`, `JPG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI` | `PNG`, `JPG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `PDF`, `ZIP` | **Tier 1 (Native Rust)** |
| **Vector Graphics** | `SVG` | `PNG`, `JPG`, `WebP`, `ICO`, `PDF` | **Tier 1 (Native Rust)** |
| **PDF Studio** | `PDF`, Multiple Images, Image `ZIP`/`CBZ` | `PNG`, `JPG`, `WebP`, `TXT`, `MD`, Merged `PDF`, Split `PDF`s | **Tier 1 (Native Rust / Hayro)** |
| **Markup & Docs** | `MD`, `HTML`, `TXT`, `DOCX` | `PDF`, `HTML`, `MD`, `TXT`, `DOCX`, `EPUB` | **Tier 1 (Native Rust)** |
| **E-Books** | `EPUB` | `MD`, `HTML`, `TXT`, `PDF` | **Tier 1 (Native Rust)** |
| **Subtitles** | `SRT`, `VTT`, `ASS`, `SSA` | `SRT`, `VTT`, `ASS`, `TXT` | **Tier 1 (Native Rust)** |
| **Archives** | `ZIP`, `CBZ`, Any Files | `Extract Folder`, `ZIP`, Combined `PDF` *(from image ZIP/CBZ)* | **Tier 1 (Native Rust)** |
| **Data & Sheets** | `CSV`, `JSON`, `YAML`, `TOML`, `XLSX`, `XLS`, `ODS` | `CSV`, `JSON`, `YAML`, `TOML`, `XLSX` | **Tier 1 (Native Rust)** |
| **Rich Publishing** | `DOCX`, `EPUB`, `RTF`, `ODT`, `RST`, `TEX` | `MD`, `HTML`, `DOCX`, `EPUB`, `ODT`, `RTF`, `TXT` | **Tier 2 (Pandoc)** |
| **Office Suite** | `DOCX`, `DOC`, `XLSX`, `XLS`, `PPTX`, `PPT`, `ODT`, `ODS`, `ODP` | `PDF`, `DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS`, `ODP`, `PNG` *(2-hop)* | **Tier 2 (LibreOffice)** |

---

## CLI & AI Agent Automation

```bash
# Inspect available offline engines and limits as JSON
reforma capabilities --json

# Check valid target formats for a file
reforma targets report.pdf --json

# Convert files headlessly (JSON output for scripts & agents)
reforma convert photo1.png photo2.png --to webp --json

# Shrink image to fit under 8 MB for Discord
reforma convert big.png --to jpg --target-size-kb 8000 --json

# Combine multiple images into one PDF
reforma convert scan1.jpg scan2.jpg --to pdf --merge --json

# Open Quick Reforma flyout for selected files
reforma --quick-pick report.docx chart.svg
```

---

## Frequently Asked Questions

- **Is Reforma really 100% offline?** Yes—all Tier 1 conversions run locally in compiled Rust, and Tier 2 engines (LibreOffice, Pandoc, Poppler) run locally on your machine. Zero files are ever uploaded.
- **Is Reforma free for commercial use?** Yes, Reforma is open-source under the MIT License.
- **Where can I download installers?** Grab the latest Windows (`.exe`, `.msi`), macOS (Apple Silicon & Intel `.dmg`), and Linux (`.AppImage`, `.deb`, `.rpm`) packages on the [GitHub Releases](https://github.com/softwarebrotherhood/reforma/releases) page or the [Official Website](https://softwarebrotherhood.github.io/reforma/).

---

## Development Setup

```bash
npm install
npm test
npm run build
cd src-tauri && cargo test --lib
npm run tauri build
```

---

## Support SoftwareBrotherHood

Reforma is 100% free, open-source, and offline with zero ads or telemetry. If Reforma saves you time:

- **Donate on Ko-fi:** [ko-fi.com/softwarebrotherhood](https://ko-fi.com/softwarebrotherhood)
- **Give us a Star on GitHub:** [github.com/softwarebrotherhood/reforma](https://github.com/softwarebrotherhood/reforma)

---

## License

Free & open-source under the **MIT License** ([LICENSE](LICENSE)) — crafted by **SoftwareBrotherHood**.

---

## Credits & Open-Source Libraries

Reforma is made possible by an extraordinary ecosystem of open-source projects, maintainers, and contributors. Thank you to everyone behind the libraries and tools we rely on:

### Desktop Runtime & Native Rust Conversion Engines (Tier 1)

| Library / Crate | Role in Reforma | License |
| :--- | :--- | :--- |
| [Rust](https://www.rust-lang.org/) | Core systems language powering all local Tier 1 engines | MIT / Apache-2.0 |
| [Tauri v2](https://tauri.app/) & Official Plugins (`dialog`, `fs`, `notification`, `opener`, `single-instance`, `global-shortcut`) | Lightweight cross-platform desktop runtime, system tray, native titlebars & OS integration | MIT / Apache-2.0 |
| [image (`image-rs`)](https://github.com/image-rs/image) | Raster decoding, encoding & Lanczos3 resizing (`PNG`, `JPG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`) | MIT / Apache-2.0 |
| [resvg](https://github.com/linebender/resvg) | Pure-Rust SVG rendering engine with system font support | MPL-2.0 / Apache-2.0 |
| [ico](https://github.com/mdsteele/rust-ico) | Multi-resolution Windows `.ico` icon encoder | MIT |
| [hayro](https://github.com/LaurenzV/hayro) | Pure-Rust PDF rasterizer (`PDF → PNG/JPG/WebP` & inline previews) | Apache-2.0 |
| [lopdf](https://github.com/J-F-Liu/lopdf) | PDF merge, split/page-range extraction, text extraction & PDF assembly | MIT |
| [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) | CommonMark Markdown parser & HTML generator | MIT |
| [html2text](https://github.com/jugglerchris/rust-html2text) | HTML to readable plain-text extraction | MIT |
| [calamine](https://github.com/tafia/calamine) | Pure-Rust spreadsheet reader (`XLSX`, `XLS`, `ODS`) | MIT |
| [rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | Pure-Rust Excel `.xlsx` writer | MIT / Apache-2.0 |
| [serde](https://serde.rs/), [serde_json](https://github.com/serde-rs/json), [serde_yaml](https://github.com/dtolnay/serde-yaml), [toml](https://github.com/toml-rs/toml), [csv](https://github.com/BurntSushi/rust-csv) | High-speed structured data conversion (`CSV`, `JSON`, `YAML`, `TOML`) | MIT / Apache-2.0 |
| [zip](https://github.com/zip-rs/zip2) & [quick-xml](https://github.com/tafia/quick-xml) | `ZIP`/`CBZ` archive handling, `DOCX` & `EPUB 3.0` XML containers | MIT |
| [rayon](https://github.com/rayon-rs/rayon) | Work-stealing parallel batch file conversion | MIT / Apache-2.0 |
| [clap](https://github.com/clap-rs/clap), [anyhow](https://github.com/dtolnay/anyhow), [dirs](https://github.com/soc/dirs-rs), [base64](https://github.com/marshallpierce/rust-base64), [trash](https://github.com/Byron/trash-rs), [winreg](https://github.com/gentoo90/winreg-rs), [tempfile](https://github.com/Stebalien/tempfile) | Headless JSON CLI, safe OS Recycle Bin / Trash, Windows `HKCU` context menus & test utilities | MIT / Apache-2.0 |

### Frontend UI & Tooling

| Library | Role in Reforma | License |
| :--- | :--- | :--- |
| [React 19](https://react.dev/) | Declarative user interface | MIT |
| [TypeScript](https://www.typescriptlang.org/) | End-to-end type safety | Apache-2.0 |
| [Tailwind CSS v4](https://tailwindcss.com/) | Adaptive Microsoft Fluent 2, Apple HIG & GNOME Adwaita styling | MIT |
| [Lucide (`lucide-react`)](https://lucide.dev/) | Clean open-source iconography | ISC |
| [Vite](https://vite.dev/) & [Vitest](https://vitest.dev/) | Build toolchain & frontend unit testing | MIT |

### Optional Local Power Engines (Tier 2 — Auto-Detected on Your Device)

| Tool | Role When Installed Locally | License |
| :--- | :--- | :--- |
| [LibreOffice](https://www.libreoffice.org/) | Full local Office suite conversion (`DOCX`, `XLSX`, `PPTX`, `ODT`, `ODS`, `ODP` ↔ `PDF`) | MPL-2.0 |
| [Pandoc](https://pandoc.org/) | Universal local document publishing (`DOCX`, `EPUB`, `RTF`, `ODT`, `RST`, `TEX`, `MD`, `HTML`) | GPL-2.0+ |
| [Poppler](https://poppler.freedesktop.org/) | Optional high-DPI local PDF rendering & extraction utilities | GPL-2.0+ |

---

## Special Thank You

A heartfelt thank you to every open-source maintainer who shares their work freely with the world, to every user who tests, shares, stars, or supports **SoftwareBrotherHood**, and to **GitHub** for empowering open-source developers everywhere with source hosting, Actions CI/CD, Releases, and GitHub Pages.

```text
                   ▄▄████████████▄▄
               ▄██████████████████████▄
             ▄█████▀▀████████████▀▀█████▄
           ▄██████    ▀████████▀    ██████▄
          ████████                  ████████
         █████████                  █████████
        █████████                    █████████
        █████████                    █████████
        █████████                    █████████
         █████████                  █████████
          ██████████▄▄          ▄▄██████████
          ████▀▀████████▄▄  ▄▄██████████████
           ▀███▄  ▀▀███        ███████████▀
             ▀███▄▄  ▀▀        █████████▀
               ▀███████        ███████▀
                  ▀▀███        ███▀▀

    ★  SPECIAL THANK YOU TO GITHUB & OPEN SOURCE  ♥
     Crafted with gratitude by SoftwareBrotherHood
      Reforma · Free Forever · 100% Local Offline
```
