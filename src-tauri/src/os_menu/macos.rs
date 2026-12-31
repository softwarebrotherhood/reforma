use crate::types::OsMenuStatus;
use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};

pub struct MacWorkflowSpec {
    pub folder_name: &'static str,
    pub menu_title: &'static str,
    pub cli_flags: &'static str,
}

pub const MAC_WORKFLOWS: &[MacWorkflowSpec] = &[
    MacWorkflowSpec {
        folder_name: "Convert with Reforma.workflow",
        menu_title: "Convert with Reforma...",
        cli_flags: "--quick-pick",
    },
    MacWorkflowSpec {
        folder_name: "Reforma - Convert to PDF.workflow",
        menu_title: "Reforma: Convert to PDF",
        cli_flags: "--to pdf --files",
    },
    MacWorkflowSpec {
        folder_name: "Reforma - Convert to WebP.workflow",
        menu_title: "Reforma: Convert to WebP",
        cli_flags: "--to webp --files",
    },
];

pub fn generate_info_plist(menu_title: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>NSServices</key>
	<array>
		<dict>
			<key>NSMenuItem</key>
			<dict>
				<key>default</key>
				<string>{menu_title}</string>
			</dict>
			<key>NSMessage</key>
			<string>runWorkflowAsService</string>
			<key>NSRequiredContext</key>
			<dict>
				<key>NSApplicationIdentifier</key>
				<string>com.apple.finder</string>
			</dict>
			<key>NSSendFileTypes</key>
			<array>
				<string>public.item</string>
			</array>
		</dict>
	</array>
</dict>
</plist>
"#
    )
}

pub fn generate_document_wflow(exe_path: &Path, cli_flags: &str) -> String {
    let escaped_exe = exe_path.to_string_lossy().replace('"', "\\\"");
    let script = format!("\"{}\" {} \"$@\"", escaped_exe, cli_flags);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>AMApplicationBuild</key>
	<string>523</string>
	<key>AMApplicationVersion</key>
	<string>2.10</string>
	<key>AMDocumentVersion</key>
	<string>2</string>
	<key>actions</key>
	<array>
		<dict>
			<key>action</key>
			<dict>
				<key>AMActionVersion</key>
				<string>2.0.3</string>
				<key>AMBundleIdentifier</key>
				<string>com.apple.RunShellScript</string>
				<key>AMName</key>
				<string>Run Shell Script</string>
				<key>ActionParameters</key>
				<dict>
					<key>COMMAND_STRING</key>
					<string>{script}</string>
					<key>CheckedForUserDefaultShell</key>
					<true/>
					<key>inputMethod</key>
					<integer>1</integer>
					<key>shell</key>
					<string>/bin/zsh</string>
					<key>source</key>
					<string></string>
				</dict>
				<key>BundleIdentifier</key>
				<string>com.apple.RunShellScript</string>
			</dict>
		</dict>
	</array>
	<key>workflowMetaData</key>
	<dict>
		<key>applicationBundleID</key>
		<string>com.apple.finder</string>
		<key>serviceApplicationBundleID</key>
		<string>com.apple.finder</string>
		<key>serviceInputTypeIdentifier</key>
		<string>com.apple.Automator.fileSystemObject</string>
		<key>workflowTypeIdentifier</key>
		<string>com.apple.Automator.servicesMenu</string>
	</dict>
</dict>
</plist>
"#
    )
}

fn services_dir() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join("Library").join("Services"))
}

pub fn get_status() -> Result<OsMenuStatus> {
    let mut installed_paths = Vec::new();
    if let Some(dir) = services_dir() {
        for wf in MAC_WORKFLOWS {
            let p = dir.join(wf.folder_name);
            if p.exists() {
                installed_paths.push(p.display().to_string());
            }
        }
    }

    let installed = !installed_paths.is_empty();
    Ok(OsMenuStatus {
        platform: "macos".into(),
        installed,
        supported_targets: vec!["Finder Quick Actions (~/Library/Services/*.workflow)".into()],
        details: if installed {
            format!(
                "Installed {} Finder Quick Actions in ~/Library/Services. Right-click any file in Finder → Quick Actions.",
                installed_paths.len()
            )
        } else {
            "Not yet installed. Enable to install Finder Quick Actions for instant right-click conversions.".into()
        },
        requires_admin: false,
        installed_paths,
    })
}

pub fn install(exe_path: &Path) -> Result<OsMenuStatus> {
    let dir = services_dir().ok_or_else(|| anyhow::anyhow!("Could not locate macOS home directory"))?;
    fs::create_dir_all(&dir)?;

    for wf in MAC_WORKFLOWS {
        let contents = dir.join(wf.folder_name).join("Contents");
        fs::create_dir_all(&contents)?;
        fs::write(contents.join("Info.plist"), generate_info_plist(wf.menu_title))?;
        fs::write(
            contents.join("document.wflow"),
            generate_document_wflow(exe_path, wf.cli_flags),
        )?;
    }

    get_status()
}

pub fn uninstall() -> Result<OsMenuStatus> {
    if let Some(dir) = services_dir() {
        for wf in MAC_WORKFLOWS {
            let p = dir.join(wf.folder_name);
            if p.exists() {
                let _ = fs::remove_dir_all(&p);
            }
        }
    }
    get_status()
}
