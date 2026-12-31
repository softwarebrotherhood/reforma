# Reforma — by SoftwareBrotherHood

> **100% Local, Privacy-First, Cross-Platform Document, Image, E-Book, Subtitle, Archive & Data Converter**  
> Built with **Tauri v2 (Rust + React/TypeScript)** with authentic **Microsoft Fluent 2 (Windows)**, **Apple HIG (macOS)**, and **GNOME Adwaita (Linux)** interfaces.

<p align="left">
  <a href="https://softwarebrotherhood.github.io/reforma"><img src="https://img.shields.io/badge/Website-reforma-0067C0?style=for-the-badge" alt="Official Website"></a>
  <a href="https://ko-fi.com/softwarebrotherhood"><img src="https://img.shields.io/badge/Donate%20on%20Ko--fi-Support%20SoftwareBrotherHood-FF5E5B?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Donate on Ko-fi"></a>
  <a href="https://github.com/softwarebrotherhood/reforma/stargazers"><img src="https://img.shields.io/badge/Give%205%20Stars-GitHub-181717?style=flat-square&logo=github" alt="Star on GitHub"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-0067C0?style=flat-square" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-007AFF?style=flat-square" alt="Cross-Platform">
  <img src="https://img.shields.io/badge/Privacy-100%25%20Offline%20%E2%80%A2%20Zero%20Telemetry-107C10?style=flat-square" alt="100% Offline">
</p>

---

## Why Reforma?

Stop uploading sensitive invoices, contracts, spreadsheets, e-books, and personal photos to ad-filled online converters. **Reforma** runs **100% locally on your CPU** at native Rust speed—with a native OS desktop interface, a keyboard-first **Quick Reforma** flyout, **OS Right-Click Context Menus**, a machine-readable **JSON CLI**, and **1-click AI Agent Skill installation**.

### Key Features
- **Adaptive Native Desktop Design:** Automatically renders in **Microsoft Fluent 2** on Windows 11, **Apple HIG** on macOS, and **GNOME Adwaita** on Linux, synced with your native Light/Dark window titlebar.
- **Two-Tier Local Engine Strategy:**
  - **Tier 1 (Zero Dependencies, Compiled in Rust):** Raster Images, SVG, Multi-size ICO, Target-Size Shrink (*fit under 250 KB / 2 MB / 8 MB Discord / 16 MB WhatsApp / custom KB*), Pure-Rust PDF rasterizer (`hayro`), PDF Merge/Split/Extract, Markdown/HTML/TXT/DOCX, **EPUB E-books**, **SRT/VTT/ASS Subtitles**, **ZIP/CBZ Archives**, and **CSV/JSON/YAML/TOML/XLSX**.
  - **Tier 2 (Auto-Detected Local Power Engines):** Automatically detects local **Pandoc**, **LibreOffice** (with short ASCII staging paths to prevent Windows long-path/Unicode failures), and **Poppler** without bloating the ~8 MB installer.
- **Native OS Menu Integrations (Zero Admin / Root Required):**
  - **Windows 10 & 11:** Tailored `HKCU` cascading submenus per file type + 180ms multi-file selection batching.
  - **macOS:** Native Finder Quick Action `.workflow` bundles in `~/Library/Services`.
  - **Linux:** User-space integration for KDE Dolphin, GNOME Nautilus, Cinnamon Nemo, and XFCE Thunar.
- **Quick Reforma Flyout + System Tray:** Press `Ctrl+Alt+R` (`Cmd+Option+R` on macOS) or click the tray icon—press `Tab` to flip between **Convert** formats and **Quick Tools**.
- **Built for Power Users & AI Agents:**
  - Remembers your preferred target format per source extension & last output folder.
  - Reorder files (`Alt+↑` / `Alt+↓`) before merging images or PDFs, preview converted outputs inline, and browse Recent History.
  - Safe *"Replace Original"* sends replaced originals to your OS **Recycle Bin / Trash** (never permanent delete).
  - **True Portable Mode:** Place an empty `reforma.portable` file next to the executable to keep settings portable without modifying system entries.
  - **JSON CLI + 1-Click AI Agent Skill Installer:** Connect Reforma's offline CLI directly to Claude Code, Codex, Cursor, or Antigravity from Settings.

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
# Inspect available offline engines and capabilities as JSON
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
