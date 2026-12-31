pub mod linux;
pub mod macos;
pub mod windows;

use crate::types::OsMenuStatus;
use anyhow::Result;
use std::path::PathBuf;

pub fn current_exe_path() -> Result<PathBuf> {
    Ok(std::env::current_exe()?)
}

pub fn get_status() -> Result<OsMenuStatus> {
    #[cfg(target_os = "windows")]
    {
        windows::get_status()
    }
    #[cfg(target_os = "macos")]
    {
        macos::get_status()
    }
    #[cfg(target_os = "linux")]
    {
        linux::get_status()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Ok(OsMenuStatus {
            platform: std::env::consts::OS.to_string(),
            installed: false,
            supported_targets: vec![],
            details: "Context menu integration is not supported on this platform.".into(),
            requires_admin: false,
            installed_paths: vec![],
        })
    }
}

pub fn install() -> Result<OsMenuStatus> {
    let exe = current_exe_path()?;
    #[cfg(target_os = "windows")]
    {
        windows::install(&exe)
    }
    #[cfg(target_os = "macos")]
    {
        macos::install(&exe)
    }
    #[cfg(target_os = "linux")]
    {
        linux::install(&exe)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = exe;
        get_status()
    }
}

pub fn uninstall() -> Result<OsMenuStatus> {
    #[cfg(target_os = "windows")]
    {
        windows::uninstall()
    }
    #[cfg(target_os = "macos")]
    {
        macos::uninstall()
    }
    #[cfg(target_os = "linux")]
    {
        linux::uninstall()
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        get_status()
    }
}
