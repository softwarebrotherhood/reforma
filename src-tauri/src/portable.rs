use crate::types::PortableStatus;
use std::path::{Path, PathBuf};

pub const PORTABLE_MARKER_NAME: &str = "reforma.portable";

pub fn detect_portable_status_for_exe(exe_path: &Path) -> PortableStatus {
    let base_dir = exe_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // On macOS inside Reforma.app/Contents/MacOS/Reforma, check beside Reforma.app
    let marker_dir = if cfg!(target_os = "macos")
        && base_dir
            .to_string_lossy()
            .ends_with(".app/Contents/MacOS")
    {
        base_dir
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or(base_dir)
    } else {
        base_dir
    };

    let marker_path = marker_dir.join(PORTABLE_MARKER_NAME);
    let is_portable = marker_path.is_file();

    let data_dir = if is_portable {
        marker_dir.join("data")
    } else {
        dirs::config_dir()
            .unwrap_or_else(|| marker_dir.clone())
            .join("Reforma")
    };

    PortableStatus {
        is_portable,
        data_dir: data_dir.display().to_string(),
        marker_path: marker_path.display().to_string(),
    }
}

pub fn get_portable_status() -> PortableStatus {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("reforma"));
    detect_portable_status_for_exe(&exe)
}
