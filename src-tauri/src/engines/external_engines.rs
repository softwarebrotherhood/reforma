use crate::types::{normalize_ext, EngineStatus};
use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

pub const PANDOC_INPUTS: &[&str] = &["md", "html", "docx", "odt", "rtf", "epub", "rst", "tex"];
pub const PANDOC_OUTPUTS: &[&str] = &["md", "html", "docx", "odt", "rtf", "epub", "rst", "txt"];

pub const LIBREOFFICE_INPUTS: &[&str] = &[
    "docx", "doc", "odt", "rtf", "xlsx", "xls", "ods", "pptx", "ppt", "odp", "html", "txt",
];
pub const LIBREOFFICE_OUTPUTS: &[&str] = &[
    "pdf", "docx", "odt", "xlsx", "ods", "pptx", "odp", "html", "txt",
];

static WORK_COUNTER: AtomicU64 = AtomicU64::new(1);

#[derive(Debug, Clone)]
pub struct DetectedExternals {
    pub pandoc: Option<DetectedBinary>,
    pub libreoffice: Option<DetectedBinary>,
    pub pdftoppm: Option<DetectedBinary>,
}

#[derive(Debug, Clone)]
pub struct DetectedBinary {
    pub path: PathBuf,
    pub version: Option<String>,
}

/// Allocates a short ASCII per-user staging directory (prevents Windows deep-TEMP / Unicode path failures in soffice).
pub fn create_short_staging_dir(prefix: &str) -> Result<PathBuf> {
    let base = if cfg!(windows) {
        dirs::data_local_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("Reforma")
            .join("w")
    } else {
        dirs::cache_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("reforma")
            .join("w")
    };
    let seq = WORK_COUNTER.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let dir = base.join(format!("{}_{}_{}", prefix, pid, seq));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn find_binary(name: &str, extra_candidates: &[&str]) -> Option<PathBuf> {
    let candidates_names: Vec<String> = if cfg!(windows) && !name.ends_with(".exe") {
        vec![format!("{}.exe", name), name.to_string()]
    } else {
        vec![name.to_string()]
    };

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for bin_name in &candidates_names {
                let candidate = dir.join(bin_name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    for raw in extra_candidates {
        let p = PathBuf::from(raw);
        if p.is_file() {
            return Some(p);
        }
    }

    None
}

fn probe_version(path: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new(path).args(args).output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let combined = if stdout.trim().is_empty() {
        stderr
    } else {
        stdout
    };
    combined
        .lines()
        .find(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
}

pub fn detect_external_engines() -> DetectedExternals {
    let pandoc_extras: Vec<String> = if cfg!(windows) {
        let mut v = vec![
            r"C:\Program Files\Pandoc\pandoc.exe".to_string(),
            r"C:\Program Files (x86)\Pandoc\pandoc.exe".to_string(),
        ];
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            v.push(format!(r"{}\Pandoc\pandoc.exe", local));
        }
        v
    } else if cfg!(target_os = "macos") {
        vec![
            "/opt/homebrew/bin/pandoc".to_string(),
            "/usr/local/bin/pandoc".to_string(),
        ]
    } else {
        vec![
            "/usr/bin/pandoc".to_string(),
            "/usr/local/bin/pandoc".to_string(),
        ]
    };
    let pandoc_refs: Vec<&str> = pandoc_extras.iter().map(|s| s.as_str()).collect();
    let pandoc = find_binary("pandoc", &pandoc_refs).map(|path| {
        let version = probe_version(&path, &["--version"]);
        DetectedBinary { path, version }
    });

    let lo_extras: &[&str] = if cfg!(windows) {
        &[
            r"C:\Program Files\LibreOffice\program\soffice.exe",
            r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
        ]
    } else if cfg!(target_os = "macos") {
        &["/Applications/LibreOffice.app/Contents/MacOS/soffice"]
    } else {
        &[
            "/usr/bin/soffice",
            "/usr/bin/libreoffice",
            "/snap/bin/libreoffice",
        ]
    };
    let libreoffice = find_binary("soffice", lo_extras)
        .or_else(|| find_binary("libreoffice", lo_extras))
        .map(|path| {
            let version = probe_version(&path, &["--version"]);
            DetectedBinary { path, version }
        });

    let poppler_extras: &[&str] = if cfg!(windows) {
        &[r"C:\Program Files\poppler\Library\bin\pdftoppm.exe"]
    } else if cfg!(target_os = "macos") {
        &["/opt/homebrew/bin/pdftoppm", "/usr/local/bin/pdftoppm"]
    } else {
        &["/usr/bin/pdftoppm"]
    };
    let pdftoppm = find_binary("pdftoppm", poppler_extras).map(|path| {
        let version = probe_version(&path, &["-v"]);
        DetectedBinary { path, version }
    });

    DetectedExternals {
        pandoc,
        libreoffice,
        pdftoppm,
    }
}

pub fn build_engine_statuses(detected: &DetectedExternals) -> Vec<EngineStatus> {
    let mut pandoc_hints = HashMap::new();
    pandoc_hints.insert("windows".into(), "winget install JohnMacFarlane.Pandoc".into());
    pandoc_hints.insert("macos".into(), "brew install pandoc".into());
    pandoc_hints.insert("linux".into(), "sudo apt install pandoc".into());

    let mut lo_hints = HashMap::new();
    lo_hints.insert(
        "windows".into(),
        "winget install TheDocumentFoundation.LibreOffice".into(),
    );
    lo_hints.insert("macos".into(), "brew install --cask libreoffice".into());
    lo_hints.insert("linux".into(), "sudo apt install libreoffice".into());

    let mut poppler_hints = HashMap::new();
    poppler_hints.insert("windows".into(), "winget install oschwartz10612.Poppler".into());
    poppler_hints.insert("macos".into(), "brew install poppler".into());
    poppler_hints.insert("linux".into(), "sudo apt install poppler-utils".into());

    vec![
        EngineStatus {
            id: "native-image".into(),
            name: "Native Image, SVG & Shrink Engine".into(),
            tier: 1,
            available: true,
            version: Some("Built-in Rust".into()),
            binary_path: None,
            description: "Offline raster & SVG conversion with resizing, target-size shrinking, multi-size ICO, and EXIF metadata stripping.".into(),
            unlocked_formats: vec![
                "PNG".into(), "JPG".into(), "WebP".into(), "GIF".into(), "BMP".into(), "TIFF".into(), "ICO".into(), "QOI".into(), "SVG".into()
            ],
            install_hints: HashMap::new(),
            website_url: "https://github.com/softwarebrotherhood/reforma".into(),
        },
        EngineStatus {
            id: "native-pdf".into(),
            name: "Native PDF Engine (Hayro + lopdf)".into(),
            tier: 1,
            available: true,
            version: Some("Built-in Rust".into()),
            binary_path: None,
            description: "Pure-Rust PDF rasterization, Images/CBZ-to-PDF, PDF merge, page-range extraction, splitting, and text extraction.".into(),
            unlocked_formats: vec!["PDF".into(), "Merge PDF".into(), "Split PDF".into(), "PDF → TXT/MD".into(), "PDF → Images".into()],
            install_hints: HashMap::new(),
            website_url: "https://github.com/softwarebrotherhood/reforma".into(),
        },
        EngineStatus {
            id: "native-docs-data".into(),
            name: "Native Docs, E-Book, Subtitle, Archive & Data Engine".into(),
            tier: 1,
            available: true,
            version: Some("Built-in Rust".into()),
            binary_path: None,
            description: "Zero-dependency Markdown, HTML, TXT, DOCX, EPUB e-books, SRT/VTT/ASS subtitles, ZIP/CBZ archives, and CSV/JSON/YAML/TOML/XLSX.".into(),
            unlocked_formats: vec![
                "MD".into(), "HTML".into(), "DOCX".into(), "EPUB".into(), "SRT/VTT/ASS".into(), "ZIP/CBZ".into(), "CSV".into(), "JSON".into(), "YAML".into(), "TOML".into(), "XLSX".into()
            ],
            install_hints: HashMap::new(),
            website_url: "https://github.com/softwarebrotherhood/reforma".into(),
        },
        EngineStatus {
            id: "pandoc".into(),
            name: "Pandoc Document Engine".into(),
            tier: 2,
            available: detected.pandoc.is_some(),
            version: detected.pandoc.as_ref().and_then(|d| d.version.clone()),
            binary_path: detected.pandoc.as_ref().map(|d| d.path.display().to_string()),
            description: "Optional local engine for rich publishing formats: RTF, ODT, LaTeX, RST, styled EPUB, and rich DOCX.".into(),
            unlocked_formats: vec!["RTF".into(), "ODT".into(), "RST".into(), "LaTeX".into(), "Rich DOCX/EPUB".into()],
            install_hints: pandoc_hints,
            website_url: "https://pandoc.org/installing.html".into(),
        },
        EngineStatus {
            id: "libreoffice".into(),
            name: "LibreOffice Headless Suite".into(),
            tier: 2,
            available: detected.libreoffice.is_some(),
            version: detected.libreoffice.as_ref().and_then(|d| d.version.clone()),
            binary_path: detected.libreoffice.as_ref().map(|d| d.path.display().to_string()),
            description: "Optional local engine for pixel-perfect Office documents: DOCX, DOC, XLSX, XLS, PPTX, PPT, ODT, ODS, ODP → PDF (short-path hardened).".into(),
            unlocked_formats: vec!["DOCX → PDF".into(), "PPTX → PDF/PNG".into(), "XLSX → PDF".into(), "DOC/XLS/PPT".into(), "ODT/ODS/ODP".into()],
            install_hints: lo_hints,
            website_url: "https://www.libreoffice.org/download/".into(),
        },
        EngineStatus {
            id: "poppler".into(),
            name: "Poppler PDF Rasterizer (pdftoppm)".into(),
            tier: 2,
            available: detected.pdftoppm.is_some(),
            version: detected.pdftoppm.as_ref().and_then(|d| d.version.clone()),
            binary_path: detected.pdftoppm.as_ref().map(|d| d.path.display().to_string()),
            description: "Optional extra PDF rasterizer alongside built-in pure-Rust Hayro rendering.".into(),
            unlocked_formats: vec!["High-DPI PDF → PNG/JPG/WebP".into()],
            install_hints: poppler_hints,
            website_url: "https://poppler.freedesktop.org/".into(),
        },
    ]
}

fn run_command_with_timeout(mut cmd: Command, timeout: Duration) -> Result<std::process::Output> {
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().context("Failed to spawn external engine process")?;
    let start = Instant::now();

    loop {
        if let Some(_status) = child.try_wait()? {
            return child.wait_with_output().map_err(Into::into);
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Err(anyhow!(
                "External engine timed out after {} seconds and was terminated.",
                timeout.as_secs()
            ));
        }
        std::thread::sleep(Duration::from_millis(60));
    }
}

pub fn convert_with_pandoc(
    pandoc_bin: &Path,
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
) -> Result<()> {
    let dst = normalize_ext(target_ext);
    let src_ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_else(|| "txt".into());

    // Short ASCII staging avoids Windows deep-path / Unicode argument issues
    let work_dir = create_short_staging_dir("pan")?;
    let staged_in = work_dir.join(format!("in.{}", src_ext));
    let staged_out = work_dir.join(format!("out.{}", dst));
    fs::copy(input_path, &staged_in)?;

    let mut cmd = Command::new(pandoc_bin);
    cmd.arg(&staged_in).arg("-o").arg(&staged_out);
    if dst == "html" {
        cmd.arg("--standalone");
    }

    let result = run_command_with_timeout(cmd, Duration::from_secs(90));
    match result {
        Ok(output) if output.status.success() && staged_out.is_file() => {
            fs::copy(&staged_out, output_path)?;
            let _ = fs::remove_dir_all(&work_dir);
            Ok(())
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let _ = fs::remove_dir_all(&work_dir);
            Err(anyhow!("Pandoc failed: {}", stderr))
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&work_dir);
            Err(e)
        }
    }
}

pub fn convert_with_libreoffice(
    soffice_bin: &Path,
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
) -> Result<()> {
    let dst = normalize_ext(target_ext);
    let src_ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_else(|| "docx".into());

    // Short ASCII staging directory + isolated profile (prevents long-path & concurrent lock failures on Windows)
    let work_dir = create_short_staging_dir("lo")?;
    let profile_dir = work_dir.join("p");
    let out_dir = work_dir.join("o");
    fs::create_dir_all(&profile_dir)?;
    fs::create_dir_all(&out_dir)?;

    let staged_in = work_dir.join(format!("in.{}", src_ext));
    fs::copy(input_path, &staged_in)?;

    let profile_url = format!(
        "file:///{}",
        profile_dir.to_string_lossy().replace('\\', "/")
    );

    let mut cmd = Command::new(soffice_bin);
    cmd.arg(format!("-env:UserInstallation={}", profile_url))
        .args(["--headless", "--norestore", "--nofirststartwizard", "--convert-to"])
        .arg(&dst)
        .arg("--outdir")
        .arg(&out_dir)
        .arg(&staged_in);

    let result = run_command_with_timeout(cmd, Duration::from_secs(120));
    match result {
        Ok(output) if output.status.success() => {
            let produced = out_dir.join(format!("in.{}", dst));
            let source_file = if produced.is_file() {
                produced
            } else {
                fs::read_dir(&out_dir)?
                    .filter_map(|e| e.ok().map(|x| x.path()))
                    .find(|p| p.is_file())
                    .ok_or_else(|| {
                        anyhow!("LibreOffice exited successfully but produced no output file")
                    })?
            };
            let meta = fs::metadata(&source_file)?;
            if meta.len() == 0 {
                let _ = fs::remove_dir_all(&work_dir);
                return Err(anyhow!("LibreOffice produced an empty output file."));
            }
            fs::copy(&source_file, output_path)?;
            let _ = fs::remove_dir_all(&work_dir);
            Ok(())
        }
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let _ = fs::remove_dir_all(&work_dir);
            Err(anyhow!("LibreOffice failed: {}", stderr))
        }
        Err(e) => {
            let _ = fs::remove_dir_all(&work_dir);
            Err(e)
        }
    }
}
