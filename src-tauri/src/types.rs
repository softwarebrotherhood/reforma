use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileCategory {
    Image,
    Vector,
    Pdf,
    Document,
    Ebook,
    Subtitle,
    Archive,
    Data,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInspection {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub category: FileCategory,
    pub size_bytes: u64,
    pub suggested_targets: Vec<TargetSuggestion>,
    pub thumbnail_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetSuggestion {
    pub format: String,
    pub label: String,
    pub engine: String,
    pub tier: u8,
    pub available: bool,
    pub recommended: bool,
    pub requires_engine: Option<String>,
    pub hops: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionOptions {
    /// Image quality (1..=100) for lossy formats like JPG
    #[serde(default = "default_quality")]
    pub quality: u8,
    /// Optional max width in pixels (maintains aspect ratio)
    pub max_width: Option<u32>,
    /// Optional max height in pixels (maintains aspect ratio)
    pub max_height: Option<u32>,
    /// Optional target output file size in KB (e.g. 8000 for 8 MB Discord limit)
    #[serde(default)]
    pub target_size_kb: Option<u64>,
    /// Scale percentage for rasterization (e.g. SVG scale 100..=400, default 200)
    #[serde(default = "default_svg_scale")]
    pub svg_scale: u32,
    /// Strip EXIF / GPS metadata on re-encoding
    #[serde(default = "default_true")]
    pub strip_metadata: bool,
    /// Merge multiple inputs into a single output file (e.g. images -> 1 PDF, PDFs -> merged PDF, or files -> 1 ZIP)
    #[serde(default)]
    pub merge_output: bool,
    /// Optional page range for PDF splitting/extraction (e.g., "1-3,5")
    pub page_range: Option<String>,
    /// DPI for PDF-to-image rasterization (default 150)
    #[serde(default = "default_dpi")]
    pub pdf_dpi: u32,
    /// Pretty-print JSON/YAML/TOML outputs
    #[serde(default = "default_true")]
    pub pretty_data: bool,
    /// CSV delimiter character (default ',')
    #[serde(default = "default_delimiter")]
    pub csv_delimiter: char,
    /// Optional output directory; None means same folder as source file
    pub output_dir: Option<String>,
    /// Overwrite existing files or auto-increment filename
    #[serde(default)]
    pub overwrite: bool,
    /// Safely replace the original file by moving the source to OS Recycle Bin / Trash first
    #[serde(default)]
    pub replace_original: bool,
    /// Optional filename suffix (e.g., "_web")
    pub filename_suffix: Option<String>,
}

fn default_quality() -> u8 {
    85
}
fn default_svg_scale() -> u32 {
    200
}
fn default_dpi() -> u32 {
    150
}
fn default_delimiter() -> char {
    ','
}
fn default_true() -> bool {
    true
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            quality: 85,
            max_width: None,
            max_height: None,
            target_size_kb: None,
            svg_scale: 200,
            strip_metadata: true,
            merge_output: false,
            page_range: None,
            pdf_dpi: 150,
            pretty_data: true,
            csv_delimiter: ',',
            output_dir: None,
            overwrite: false,
            replace_original: false,
            filename_suffix: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionRequest {
    pub files: Vec<String>,
    pub target_format: String,
    #[serde(default)]
    pub options: ConversionOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversionItemResult {
    pub source_path: String,
    pub output_paths: Vec<String>,
    pub target_format: String,
    pub engine_used: String,
    pub success: bool,
    pub error: Option<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchConversionSummary {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    #[serde(default)]
    pub cancelled: bool,
    pub total_input_bytes: u64,
    pub total_output_bytes: u64,
    pub total_duration_ms: u64,
    pub results: Vec<ConversionItemResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub id: String,
    pub name: String,
    pub tier: u8,
    pub available: bool,
    pub version: Option<String>,
    pub binary_path: Option<String>,
    pub description: String,
    pub unlocked_formats: Vec<String>,
    pub install_hints: HashMap<String, String>,
    pub website_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OsMenuStatus {
    pub platform: String,
    pub installed: bool,
    pub supported_targets: Vec<String>,
    pub details: String,
    pub requires_admin: bool,
    pub installed_paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub path: String,
    pub name: String,
    pub extension: String,
    pub kind: String, // "image" | "pdf" | "text" | "unsupported"
    pub size_bytes: u64,
    pub data_url: Option<String>,
    pub text_content: Option<String>,
    pub truncated: bool,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentSkillTarget {
    pub id: String,
    pub name: String,
    pub skills_dir: String,
    pub installed: bool,
    pub skill_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PortableStatus {
    pub is_portable: bool,
    pub data_dir: String,
    pub marker_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuickPickPayload {
    pub files: Vec<String>,
    pub mode: String,
}

pub fn normalize_ext(ext: &str) -> String {
    let lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    match lower.as_str() {
        "jpeg" => "jpg".to_string(),
        "yml" => "yaml".to_string(),
        "markdown" => "md".to_string(),
        "htm" => "html".to_string(),
        "tif" => "tiff".to_string(),
        "ssa" => "ass".to_string(),
        other => other.to_string(),
    }
}

pub fn classify_extension(ext: &str) -> FileCategory {
    match normalize_ext(ext).as_str() {
        "png" | "jpg" | "webp" | "gif" | "bmp" | "tiff" | "ico" | "qoi" => FileCategory::Image,
        "svg" => FileCategory::Vector,
        "pdf" => FileCategory::Pdf,
        "epub" => FileCategory::Ebook,
        "srt" | "vtt" | "ass" => FileCategory::Subtitle,
        "zip" | "cbz" => FileCategory::Archive,
        "md" | "html" | "txt" | "docx" | "doc" | "odt" | "rtf" | "pptx" | "ppt" | "odp"
        | "rst" | "tex" => FileCategory::Document,
        "csv" | "json" | "yaml" | "toml" | "xlsx" | "xls" | "ods" => FileCategory::Data,
        _ => FileCategory::Unknown,
    }
}
