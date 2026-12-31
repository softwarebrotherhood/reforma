use crate::types::OsMenuStatus;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub fn generate_dolphin_desktop(exe_path: &Path) -> String {
    let exe = exe_path.display();
    format!(
        r#"[Desktop Entry]
Type=Service
MimeType=image/*;application/pdf;application/epub+zip;application/zip;text/markdown;text/html;text/plain;text/csv;text/vtt;application/x-subrip;application/json;application/x-yaml;application/vnd.openxmlformats-officedocument.wordprocessingml.document;application/vnd.openxmlformats-officedocument.spreadsheetml.sheet;application/vnd.openxmlformats-officedocument.presentationml.presentation;
Actions=QuickReforma;ToPdf;ToWebp;ToPng;ToJpg;OpenApp;
X-KDE-Submenu=Reforma
Icon=reforma

[Desktop Action QuickReforma]
Name=Quick Reforma...
Exec="{exe}" --quick-pick %F

[Desktop Action ToPdf]
Name=Convert to PDF
Exec="{exe}" --to pdf --files %F

[Desktop Action ToWebp]
Name=Convert to WebP
Exec="{exe}" --to webp --files %F

[Desktop Action ToPng]
Name=Convert to PNG
Exec="{exe}" --to png --files %F

[Desktop Action ToJpg]
Name=Convert to JPG
Exec="{exe}" --to jpg --files %F

[Desktop Action OpenApp]
Name=Open in Reforma
Exec="{exe}" --files %F
"#
    )
}

pub fn generate_nautilus_script(exe_path: &Path) -> String {
    let exe = exe_path.display();
    format!(
        r#"#!/usr/bin/env bash
# Reforma GNOME Nautilus Right-Click Action
IFS=$'\n'
FILES=()
for path in $NAUTILUS_SCRIPT_SELECTED_FILE_PATHS; do
  [ -n "$path" ] && FILES+=("$path")
done
if [ ${{#FILES[@]}} -gt 0 ]; then
  "{exe}" --quick-pick "${{FILES[@]}}" &
fi
"#
    )
}

pub fn generate_nemo_action(exe_path: &Path) -> String {
    let exe = exe_path.display();
    format!(
        r#"[Nemo Action]
Name=Convert with Reforma...
Comment=Convert images, PDFs, documents, ebooks, subtitles, and data locally
Exec="{exe}" --quick-pick %F
Icon-Name=reforma
Selection=any
Extensions=any;
Quote=double
"#
    )
}

pub fn generate_thunar_uca_entry(exe_path: &Path) -> String {
    let exe = exe_path.display();
    format!(
        r#"<action>
	<icon>reforma</icon>
	<name>Convert with Reforma...</name>
	<submenu></submenu>
	<unique-id>reforma-quick-convert</unique-id>
	<command>"{exe}" --quick-pick %F</command>
	<description>Convert selected documents, images, or data files locally</description>
	<range>*</range>
	<patterns>*</patterns>
	<image-files/>
	<other-files/>
	<text-files/>
</action>"#
    )
}

fn linux_targets() -> Vec<(&'static str, PathBuf)> {
    let mut list = Vec::new();
    if let Some(data) = dirs::data_local_dir() {
        list.push((
            "KDE Dolphin",
            data.join("kio").join("servicemenus").join("reforma.desktop"),
        ));
        list.push((
            "GNOME Nautilus",
            data.join("nautilus")
                .join("scripts")
                .join("Convert with Reforma"),
        ));
        list.push((
            "Cinnamon Nemo",
            data.join("nemo").join("actions").join("reforma.nemo_action"),
        ));
    }
    list
}

pub fn get_status() -> Result<OsMenuStatus> {
    let mut installed_paths = Vec::new();
    let mut supported = Vec::new();
    for (name, path) in linux_targets() {
        supported.push(name.to_string());
        if path.exists() {
            installed_paths.push(path.display().to_string());
        }
    }
    supported.push("XFCE Thunar (uca.xml)".into());

    let installed = !installed_paths.is_empty();
    Ok(OsMenuStatus {
        platform: "linux".into(),
        installed,
        supported_targets: supported,
        details: if installed {
            format!(
                "Installed user-space file manager actions ({} active). No root/sudo required.",
                installed_paths.len()
            )
        } else {
            "Not yet installed. Enable to install right-click actions for Dolphin, Nautilus, Nemo, and Thunar.".into()
        },
        requires_admin: false,
        installed_paths,
    })
}

pub fn install(exe_path: &Path) -> Result<OsMenuStatus> {
    if let Some(data) = dirs::data_local_dir() {
        let dolphin = data.join("kio").join("servicemenus").join("reforma.desktop");
        if let Some(parent) = dolphin.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&dolphin, generate_dolphin_desktop(exe_path))?;

        let nautilus = data
            .join("nautilus")
            .join("scripts")
            .join("Convert with Reforma");
        if let Some(parent) = nautilus.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&nautilus, generate_nautilus_script(exe_path))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&nautilus, fs::Permissions::from_mode(0o755));
        }

        let nemo = data.join("nemo").join("actions").join("reforma.nemo_action");
        if let Some(parent) = nemo.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&nemo, generate_nemo_action(exe_path))?;
    }

    if let Some(cfg) = dirs::config_dir() {
        let uca = cfg.join("Thunar").join("uca.xml");
        if uca.is_file() {
            if let Ok(content) = fs::read_to_string(&uca) {
                if !content.contains("reforma-quick-convert") {
                    let entry = generate_thunar_uca_entry(exe_path);
                    let updated = content.replace("</actions>", &format!("{}\n</actions>", entry));
                    let _ = fs::write(&uca, updated);
                }
            }
        }
    }

    get_status()
}

pub fn uninstall() -> Result<OsMenuStatus> {
    for (_, path) in linux_targets() {
        if path.exists() {
            let _ = fs::remove_file(&path);
        }
    }

    if let Some(cfg) = dirs::config_dir() {
        let uca = cfg.join("Thunar").join("uca.xml");
        if uca.is_file() {
            if let Ok(content) = fs::read_to_string(&uca) {
                let mut out = String::new();
                let mut rest = content.as_str();
                while let Some(a_start) = rest.find("<action>") {
                    out.push_str(&rest[..a_start]);
                    if let Some(a_end_rel) = rest[a_start..].find("</action>") {
                        let block_end = a_start + a_end_rel + "</action>".len();
                        let block = &rest[a_start..block_end];
                        if !block.contains("reforma-quick-convert") {
                            out.push_str(block);
                        }
                        rest = &rest[block_end..];
                    } else {
                        out.push_str(&rest[a_start..]);
                        rest = "";
                        break;
                    }
                }
                out.push_str(rest);
                let _ = fs::write(&uca, out);
            }
        }
    }

    get_status()
}
