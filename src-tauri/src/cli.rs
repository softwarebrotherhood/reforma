use crate::engines::external_engines;
use crate::engines::registry::ConversionRegistry;
use crate::portable;
use crate::types::ConversionOptions;
use clap::{Parser, Subcommand};

#[derive(Debug, Clone, Parser, Default)]
#[command(
    name = "reforma",
    version,
    about = "Reforma by SoftwareBrotherHood — 100% local document, image, ebook, subtitle, archive, and data converter"
)]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Option<CliSubcommand>,

    /// Target format for instant headless conversion (e.g., pdf, webp, png, jpg, xlsx, md, epub, srt, zip)
    #[arg(long = "to", short = 't')]
    pub to_format: Option<String>,

    /// Open compact Quick Reforma flyout preloaded with these files
    #[arg(long = "quick-pick", num_args = 1..)]
    pub quick_pick: Vec<String>,

    /// Files to convert or open in Reforma
    #[arg(long = "files", num_args = 1..)]
    pub files: Vec<String>,

    /// Merge multiple files into a single PDF when converting to pdf
    #[arg(long = "merge")]
    pub merge: bool,

    /// Custom output directory
    #[arg(long = "output-dir", short = 'o')]
    pub output_dir: Option<String>,

    /// Target max output size in KB for images (e.g. 8000 for 8 MB)
    #[arg(long = "target-size-kb")]
    pub target_size_kb: Option<u64>,

    /// Overwrite existing output files
    #[arg(long = "overwrite")]
    pub overwrite: bool,

    /// Emit machine-readable JSON to stdout (for scripts & AI agents)
    #[arg(long = "json")]
    pub json: bool,

    /// Launch minimized in System Tray / Menu Bar
    #[arg(long = "tray")]
    pub start_in_tray: bool,

    /// Positional file paths (for OS "Open With" or drag onto executable)
    #[arg(trailing_var_arg = true)]
    pub positional: Vec<String>,
}

#[derive(Debug, Clone, Subcommand)]
pub enum CliSubcommand {
    /// Print available offline engines and platform capabilities
    Capabilities {
        #[arg(long = "json")]
        json: bool,
    },
    /// Inspect valid target formats for a file
    Targets {
        file: String,
        #[arg(long = "json")]
        json: bool,
    },
    /// Convert files headlessly from the command line
    Convert {
        #[arg(required = true)]
        files: Vec<String>,
        #[arg(long = "to", short = 't')]
        to: String,
        #[arg(long = "output-dir", short = 'o')]
        output_dir: Option<String>,
        #[arg(long = "merge")]
        merge: bool,
        #[arg(long = "quality", default_value_t = 85)]
        quality: u8,
        #[arg(long = "target-size-kb")]
        target_size_kb: Option<u64>,
        #[arg(long = "overwrite")]
        overwrite: bool,
        #[arg(long = "json")]
        json: bool,
    },
}

impl CliArgs {
    pub fn parse_from_slice(args: &[String]) -> Self {
        Self::try_parse_from(args).unwrap_or_default()
    }

    pub fn collect_all_files(&self) -> Vec<String> {
        let mut all = Vec::new();
        for f in self
            .quick_pick
            .iter()
            .chain(self.files.iter())
            .chain(self.positional.iter())
        {
            let trimmed = f.trim();
            if !trimmed.is_empty()
                && !trimmed.starts_with('-')
                && !all.contains(&trimmed.to_string())
            {
                all.push(trimmed.to_string());
            }
        }
        all
    }

    pub fn is_quick_pick(&self) -> bool {
        !self.quick_pick.is_empty()
    }
}

/// Runs pure headless CLI subcommands (`capabilities`, `targets`, `convert`) without launching a GUI window.
/// Returns `Some(exit_code)` when handled headlessly, or `None` to proceed with normal GUI launch.
pub fn try_run_headless_cli(raw_args: &[String]) -> Option<i32> {
    let parsed = CliArgs::try_parse_from(raw_args).ok()?;
    let reg = ConversionRegistry::detect();

    match parsed.command {
        Some(CliSubcommand::Capabilities { json }) => {
            let engines = external_engines::build_engine_statuses(&reg.externals);
            let port = portable::get_portable_status();
            let payload = serde_json::json!({
                "app": "Reforma",
                "publisher": "SoftwareBrotherHood",
                "version": env!("CARGO_PKG_VERSION"),
                "os": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
                "portable": port,
                "engines": engines,
            });
            if json {
                println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
            } else {
                println!("Reforma v{} ({}/{})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
                for e in &engines {
                    println!("  [Tier {}] {} — {}", e.tier, e.name, if e.available { "Available" } else { "Not installed" });
                }
            }
            Some(0)
        }
        Some(CliSubcommand::Targets { file, json }) => match reg.inspect_file(&file) {
            Ok(info) => {
                if json {
                    println!("{}", serde_json::to_string_pretty(&info).unwrap_or_default());
                } else {
                    println!("Targets for {} (.{}):", info.name, info.extension);
                    for t in &info.suggested_targets {
                        println!(
                            "  -> {:10} [{}] ({})",
                            t.format,
                            if t.available { "ready" } else { "missing engine" },
                            t.engine
                        );
                    }
                }
                Some(0)
            }
            Err(err) => {
                let err_json = serde_json::json!({ "errorCode": "INSPECT_FAILED", "error": err.to_string() });
                eprintln!("{}", if json { err_json.to_string() } else { err.to_string() });
                Some(1)
            }
        },
        Some(CliSubcommand::Convert {
            files,
            to,
            output_dir,
            merge,
            quality,
            target_size_kb,
            overwrite,
            json,
        }) => {
            let opts = ConversionOptions {
                output_dir,
                merge_output: merge,
                quality,
                target_size_kb,
                overwrite,
                ..Default::default()
            };
            let summary = reg.convert_batch(&files, &to, &opts);
            if json {
                println!("{}", serde_json::to_string_pretty(&summary).unwrap_or_default());
            } else {
                for r in &summary.results {
                    if r.success {
                        for p in &r.output_paths {
                            println!("{}", p);
                        }
                        for w in &r.warnings {
                            eprintln!("warning: {}", w);
                        }
                    } else if let Some(ref e) = r.error {
                        eprintln!("error ({}): {}", r.source_path, e);
                    }
                }
            }
            Some(if summary.failed == 0 { 0 } else { 1 })
        }
        None if parsed.json && parsed.to_format.is_some() => {
            let files = parsed.collect_all_files();
            let to = parsed.to_format.unwrap();
            let opts = ConversionOptions {
                output_dir: parsed.output_dir,
                merge_output: parsed.merge,
                target_size_kb: parsed.target_size_kb,
                overwrite: parsed.overwrite,
                ..Default::default()
            };
            let summary = reg.convert_batch(&files, &to, &opts);
            println!("{}", serde_json::to_string_pretty(&summary).unwrap_or_default());
            Some(if summary.failed == 0 { 0 } else { 1 })
        }
        None => None,
    }
}
