use crate::types::OsMenuStatus;
use anyhow::Result;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct ContextSubAction {
    pub key: &'static str,
    pub label: &'static str,
    pub args_template: &'static str,
}

#[derive(Debug, Clone)]
pub struct ExtensionGroup {
    pub extensions: &'static [&'static str],
    pub actions: &'static [ContextSubAction],
}

const IMAGE_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_webp",
        label: "Convert to WebP",
        args_template: "--to webp --files \"%1\"",
    },
    ContextSubAction {
        key: "03_png",
        label: "Convert to PNG",
        args_template: "--to png --files \"%1\"",
    },
    ContextSubAction {
        key: "04_jpg",
        label: "Convert to JPG",
        args_template: "--to jpg --files \"%1\"",
    },
    ContextSubAction {
        key: "05_pdf",
        label: "Convert to PDF",
        args_template: "--to pdf --files \"%1\"",
    },
    ContextSubAction {
        key: "06_ico",
        label: "Convert to ICO",
        args_template: "--to ico --files \"%1\"",
    },
    ContextSubAction {
        key: "07_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

const PDF_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_png",
        label: "Convert Pages to PNG",
        args_template: "--to png --files \"%1\"",
    },
    ContextSubAction {
        key: "03_txt",
        label: "Extract Text (TXT)",
        args_template: "--to txt --files \"%1\"",
    },
    ContextSubAction {
        key: "04_md",
        label: "Convert to Markdown (MD)",
        args_template: "--to md --files \"%1\"",
    },
    ContextSubAction {
        key: "05_split",
        label: "Split All Pages",
        args_template: "--to pdf --files \"%1\"",
    },
    ContextSubAction {
        key: "06_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

const DOC_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_pdf",
        label: "Convert to PDF",
        args_template: "--to pdf --files \"%1\"",
    },
    ContextSubAction {
        key: "03_md",
        label: "Convert to Markdown (MD)",
        args_template: "--to md --files \"%1\"",
    },
    ContextSubAction {
        key: "04_html",
        label: "Convert to HTML",
        args_template: "--to html --files \"%1\"",
    },
    ContextSubAction {
        key: "05_epub",
        label: "Convert to EPUB",
        args_template: "--to epub --files \"%1\"",
    },
    ContextSubAction {
        key: "06_docx",
        label: "Convert to DOCX",
        args_template: "--to docx --files \"%1\"",
    },
    ContextSubAction {
        key: "07_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

const DATA_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_xlsx",
        label: "Convert to Excel (XLSX)",
        args_template: "--to xlsx --files \"%1\"",
    },
    ContextSubAction {
        key: "03_csv",
        label: "Convert to CSV",
        args_template: "--to csv --files \"%1\"",
    },
    ContextSubAction {
        key: "04_json",
        label: "Convert to JSON",
        args_template: "--to json --files \"%1\"",
    },
    ContextSubAction {
        key: "05_yaml",
        label: "Convert to YAML",
        args_template: "--to yaml --files \"%1\"",
    },
    ContextSubAction {
        key: "06_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

const SUBTITLE_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_srt",
        label: "Convert to SRT",
        args_template: "--to srt --files \"%1\"",
    },
    ContextSubAction {
        key: "03_vtt",
        label: "Convert to WebVTT",
        args_template: "--to vtt --files \"%1\"",
    },
    ContextSubAction {
        key: "04_txt",
        label: "Extract Plain Transcript (TXT)",
        args_template: "--to txt --files \"%1\"",
    },
    ContextSubAction {
        key: "05_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

const ARCHIVE_ACTIONS: &[ContextSubAction] = &[
    ContextSubAction {
        key: "01_quick",
        label: "Quick Reforma...",
        args_template: "--quick-pick \"%1\"",
    },
    ContextSubAction {
        key: "02_extract",
        label: "Extract Archive Here",
        args_template: "--to extract --files \"%1\"",
    },
    ContextSubAction {
        key: "03_pdf",
        label: "Combine Images inside to PDF",
        args_template: "--to pdf --files \"%1\"",
    },
    ContextSubAction {
        key: "04_studio",
        label: "Open in Reforma",
        args_template: "--files \"%1\"",
    },
];

pub const EXTENSION_GROUPS: &[ExtensionGroup] = &[
    ExtensionGroup {
        extensions: &[
            ".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tiff", ".tif", ".ico", ".svg",
            ".qoi",
        ],
        actions: IMAGE_ACTIONS,
    },
    ExtensionGroup {
        extensions: &[".pdf"],
        actions: PDF_ACTIONS,
    },
    ExtensionGroup {
        extensions: &[
            ".md", ".markdown", ".html", ".htm", ".txt", ".docx", ".doc", ".odt", ".rtf", ".epub",
            ".pptx", ".ppt", ".odp",
        ],
        actions: DOC_ACTIONS,
    },
    ExtensionGroup {
        extensions: &[".csv", ".json", ".yaml", ".yml", ".toml", ".xlsx", ".xls", ".ods"],
        actions: DATA_ACTIONS,
    },
    ExtensionGroup {
        extensions: &[".srt", ".vtt", ".ass", ".ssa"],
        actions: SUBTITLE_ACTIONS,
    },
    ExtensionGroup {
        extensions: &[".zip", ".cbz"],
        actions: ARCHIVE_ACTIONS,
    },
];

pub fn build_command_string(exe_path: &Path, args_template: &str) -> String {
    format!("\"{}\" {}", exe_path.display(), args_template)
}

pub fn all_registered_extensions() -> Vec<&'static str> {
    EXTENSION_GROUPS
        .iter()
        .flat_map(|g| g.extensions.iter().copied())
        .collect()
}

#[cfg(target_os = "windows")]
pub fn get_status() -> Result<OsMenuStatus> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let mut installed_paths = Vec::new();
    for ext in all_registered_extensions() {
        let key_path = format!(
            r"Software\Classes\SystemFileAssociations\{}\shell\Reforma",
            ext
        );
        if hkcu.open_subkey(&key_path).is_ok() {
            installed_paths.push(format!(r"HKCU\{}", key_path));
        }
    }

    let installed = !installed_paths.is_empty();
    Ok(OsMenuStatus {
        platform: "windows".into(),
        installed,
        supported_targets: vec!["Windows Explorer (HKCU Cascading Submenu)".into()],
        details: if installed {
            format!(
                "Registered smart right-click submenus for {} file extensions under HKCU (no admin rights required). On Windows 11, appears under 'Show more options'.",
                installed_paths.len()
            )
        } else {
            "Not yet installed. Enable to add a smart 'Reforma ▸' right-click submenu in Windows Explorer for all supported image, PDF, document, ebook, subtitle, archive, and data files.".into()
        },
        requires_admin: false,
        installed_paths,
    })
}

#[cfg(target_os = "windows")]
pub fn install(exe_path: &Path) -> Result<OsMenuStatus> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let icon_val = format!("\"{}\",0", exe_path.display());

    for group in EXTENSION_GROUPS {
        for ext in group.extensions {
            // Clean up any old prototype LocalMorph key if present
            let legacy_path = format!(
                r"Software\Classes\SystemFileAssociations\{}\shell\LocalMorph",
                ext
            );
            let _ = hkcu.delete_subkey_all(&legacy_path);

            let root_path = format!(
                r"Software\Classes\SystemFileAssociations\{}\shell\Reforma",
                ext
            );
            let (root_key, _) = hkcu.create_subkey(&root_path)?;
            root_key.set_value("MUIVerb", &"Reforma")?;
            root_key.set_value("Icon", &icon_val)?;
            root_key.set_value("SubCommands", &"")?;

            let (shell_key, _) = root_key.create_subkey("shell")?;
            for action in group.actions {
                let (act_key, _) = shell_key.create_subkey(action.key)?;
                act_key.set_value("MUIVerb", &action.label)?;
                act_key.set_value("Icon", &icon_val)?;
                let (cmd_key, _) = act_key.create_subkey("command")?;
                let cmd_str = build_command_string(exe_path, action.args_template);
                cmd_key.set_value("", &cmd_str)?;
            }
        }
    }

    get_status()
}

#[cfg(target_os = "windows")]
pub fn uninstall() -> Result<OsMenuStatus> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    for ext in all_registered_extensions() {
        let root_path = format!(
            r"Software\Classes\SystemFileAssociations\{}\shell\Reforma",
            ext
        );
        let _ = hkcu.delete_subkey_all(&root_path);
        let legacy_path = format!(
            r"Software\Classes\SystemFileAssociations\{}\shell\LocalMorph",
            ext
        );
        let _ = hkcu.delete_subkey_all(&legacy_path);
    }

    get_status()
}

#[cfg(not(target_os = "windows"))]
pub fn get_status() -> Result<OsMenuStatus> {
    Ok(OsMenuStatus {
        platform: "windows".into(),
        installed: false,
        supported_targets: vec!["Windows Explorer (HKCU Cascading Submenu)".into()],
        details: "Windows Registry menu installer (inactive on non-Windows host).".into(),
        requires_admin: false,
        installed_paths: vec![],
    })
}

#[cfg(not(target_os = "windows"))]
pub fn install(_exe_path: &Path) -> Result<OsMenuStatus> {
    get_status()
}

#[cfg(not(target_os = "windows"))]
pub fn uninstall() -> Result<OsMenuStatus> {
    get_status()
}
