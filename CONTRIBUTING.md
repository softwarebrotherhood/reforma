# Contributing to Reforma (SoftwareBrotherHood)

Thank you for helping build free, open-source, privacy-first software with **SoftwareBrotherHood**!

## Ways to Contribute
- **Add new conversion engines or formats** under `src-tauri/src/engines/`
- **Enhance OS integrations** (Windows 11 Sparse MSIX `IExplorerCommand`, macOS Finder extensions, Linux file managers) under `src-tauri/src/os_menu/`
- **Refine Fluent 2, Apple HIG, and GNOME Adwaita native UI details** under `src/components/` and `src/styles/theme.css`
- **Add translations** or submit structured format requests

## Development Workflow
1. Fork the repository and create a feature branch (`git checkout -b feat/my-converter`).
2. Keep Tier 1 engines **100% offline, cross-platform, and pure-Rust** wherever possible.
3. Add unit tests in `src-tauri/src/tests.rs` or `src/lib/*.test.ts`.
4. Run all checks before opening a PR:
   ```bash
   npm test
   npm run build
   cd src-tauri && cargo test
   ```
