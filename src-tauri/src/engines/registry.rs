use crate::engines::{
    archive_engine, data_engine, document_engine, ebook_engine,
    external_engines::{
        self, DetectedExternals, LIBREOFFICE_INPUTS, LIBREOFFICE_OUTPUTS, PANDOC_INPUTS,
        PANDOC_OUTPUTS,
    },
    image_engine, pdf_engine, subtitle_engine,
};
use crate::types::{
    classify_extension, normalize_ext, BatchConversionSummary, ConversionItemResult,
    ConversionOptions, FileCategory, FileInspection, FilePreview, TargetSuggestion,
};
use anyhow::{anyhow, Result};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

#[derive(Debug, Clone)]
struct GraphEdge {
    to: String,
    engine: String,
    tier: u8,
    available: bool,
    requires_engine: Option<String>,
    cost: u8,
}

pub struct ConversionRegistry {
    pub externals: DetectedExternals,
}

impl ConversionRegistry {
    pub fn detect() -> Self {
        Self {
            externals: external_engines::detect_external_engines(),
        }
    }

    pub fn inspect_file(&self, path_str: &str) -> Result<FileInspection> {
        let path = PathBuf::from(path_str);
        if !path.is_file() {
            return Err(anyhow!("File does not exist: {}", path_str));
        }
        let meta = fs::metadata(&path)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(normalize_ext)
            .unwrap_or_default();
        let category = classify_extension(&ext);
        let suggested_targets = self.suggest_targets(&ext);
        let thumbnail_data_url = image_engine::generate_thumbnail_data_url(&path);

        Ok(FileInspection {
            path: path_str.to_string(),
            name,
            extension: ext,
            category,
            size_bytes: meta.len(),
            suggested_targets,
            thumbnail_data_url,
        })
    }

    pub fn build_file_preview(path_str: &str) -> Result<FilePreview> {
        let path = PathBuf::from(path_str);
        if !path.is_file() {
            return Err(anyhow!("File does not exist: {}", path_str));
        }
        let meta = fs::metadata(&path)?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(normalize_ext)
            .unwrap_or_default();

        if image_engine::is_raster_ext(&ext) || ext == "svg" {
            let data_url = image_engine::generate_preview_image_data_url(&path, 960);
            return Ok(FilePreview {
                path: path_str.to_string(),
                name,
                extension: ext,
                kind: "image".into(),
                size_bytes: meta.len(),
                data_url,
                text_content: None,
                truncated: false,
                note: None,
            });
        }

        if ext == "pdf" {
            let data_url = pdf_engine::render_pdf_first_page_preview_data_url(&path);
            let page_count = lopdf::Document::load(&path)
                .map(|d| d.get_pages().len())
                .unwrap_or(1);
            return Ok(FilePreview {
                path: path_str.to_string(),
                name,
                extension: ext,
                kind: "pdf".into(),
                size_bytes: meta.len(),
                data_url,
                text_content: None,
                truncated: page_count > 1,
                note: Some(format!("Previewing page 1 of {}", page_count)),
            });
        }

        if matches!(
            ext.as_str(),
            "txt" | "md" | "html" | "csv" | "json" | "yaml" | "toml" | "srt" | "vtt" | "ass"
        ) {
            let raw = fs::read(&path)?;
            let max_bytes = 32 * 1024;
            let truncated = raw.len() > max_bytes;
            let slice = if truncated { &raw[..max_bytes] } else { &raw[..] };
            let text = String::from_utf8_lossy(slice).to_string();
            return Ok(FilePreview {
                path: path_str.to_string(),
                name,
                extension: ext,
                kind: "text".into(),
                size_bytes: meta.len(),
                data_url: None,
                text_content: Some(text),
                truncated,
                note: if truncated {
                    Some("Showing first 32 KB of output file".into())
                } else {
                    None
                },
            });
        }

        Ok(FilePreview {
            path: path_str.to_string(),
            name,
            extension: ext,
            kind: "unsupported".into(),
            size_bytes: meta.len(),
            data_url: None,
            text_content: None,
            truncated: false,
            note: Some("Binary format — use Open Folder to open in your default app.".into()),
        })
    }

    /// Builds the directed conversion graph and discovers direct (1-hop) + automatic 2-hop routes.
    pub fn suggest_targets(&self, src_ext: &str) -> Vec<TargetSuggestion> {
        let src = normalize_ext(src_ext);
        let edges = self.build_graph();
        let mut best: HashMap<String, (u8, Vec<String>, String, u8, bool, Option<String>)> =
            HashMap::new();

        let mut queue: VecDeque<(String, Vec<String>, String, u8, bool, Option<String>, u8)> =
            VecDeque::new();
        queue.push_back((src.clone(), vec![src.clone()], String::new(), 1, true, None, 0));

        while let Some((curr, path, first_engine, max_tier, all_avail, req, total_cost)) =
            queue.pop_front()
        {
            if path.len() > 3 {
                continue;
            }
            if let Some(adj) = edges.get(&curr) {
                for e in adj {
                    if path.contains(&e.to)
                        && !(path.len() == 1
                            && e.to == src
                            && (image_engine::is_raster_ext(&src) || src == "pdf"))
                    {
                        continue;
                    }
                    let mut next_path = path.clone();
                    next_path.push(e.to.clone());
                    let next_cost = total_cost.saturating_add(e.cost);
                    let next_tier = max_tier.max(e.tier);
                    let next_avail = all_avail && e.available;
                    let next_req = req.clone().or_else(|| e.requires_engine.clone());
                    let next_engine = if first_engine.is_empty() {
                        e.engine.clone()
                    } else if first_engine == e.engine {
                        first_engine.clone()
                    } else {
                        format!("{} → {}", first_engine, e.engine)
                    };

                    let should_replace = match best.get(&e.to) {
                        None => true,
                        Some((old_cost, _, _, _, old_avail, _)) => {
                            (next_avail && !*old_avail)
                                || (next_avail == *old_avail && next_cost < *old_cost)
                        }
                    };

                    if should_replace {
                        best.insert(
                            e.to.clone(),
                            (
                                next_cost,
                                next_path.clone(),
                                next_engine.clone(),
                                next_tier,
                                next_avail,
                                next_req.clone(),
                            ),
                        );
                    }

                    if next_path.len() == 2 && e.to != src {
                        queue.push_back((
                            e.to.clone(),
                            next_path,
                            next_engine,
                            next_tier,
                            next_avail,
                            next_req,
                            next_cost,
                        ));
                    }
                }
            }
        }

        // Always allow packing non-archive files into a ZIP archive
        if src != "zip" && src != "cbz" && !best.contains_key("zip") {
            best.insert(
                "zip".to_string(),
                (
                    5,
                    vec![src.clone(), "zip".into()],
                    "Native Archive".into(),
                    1,
                    true,
                    None,
                ),
            );
        }

        let recommended_set = recommended_targets_for(&src);
        let mut suggestions: Vec<TargetSuggestion> = best
            .into_iter()
            .map(|(fmt, (_cost, hops, engine, tier, available, req))| {
                let rec = recommended_set.contains(fmt.as_str());
                TargetSuggestion {
                    label: format_display_label(&src, &fmt),
                    format: fmt,
                    engine,
                    tier,
                    available,
                    recommended: rec,
                    requires_engine: req,
                    hops,
                }
            })
            .collect();

        suggestions.sort_by(|a, b| {
            b.recommended
                .cmp(&a.recommended)
                .then_with(|| b.available.cmp(&a.available))
                .then_with(|| a.tier.cmp(&b.tier))
                .then_with(|| a.hops.len().cmp(&b.hops.len()))
                .then_with(|| a.format.cmp(&b.format))
        });

        suggestions
    }

    fn build_graph(&self) -> HashMap<String, Vec<GraphEdge>> {
        let mut g: HashMap<String, Vec<GraphEdge>> = HashMap::new();
        let mut add = |from: &str,
                       to: &str,
                       engine: &str,
                       tier: u8,
                       available: bool,
                       req: Option<&str>,
                       cost: u8| {
            g.entry(from.to_string()).or_default().push(GraphEdge {
                to: to.to_string(),
                engine: engine.to_string(),
                tier,
                available,
                requires_engine: req.map(|s| s.to_string()),
                cost,
            });
        };

        // 1. Native Raster & SVG Image Engine (Tier 1)
        for &src in image_engine::RASTER_INPUTS {
            for &dst in image_engine::RASTER_OUTPUTS {
                let cost = if src == dst { 4 } else { 1 };
                add(src, dst, "Native Image", 1, true, None, cost);
            }
            add(src, "pdf", "Native PDF", 1, true, None, 1);
        }
        for &dst in image_engine::RASTER_OUTPUTS {
            add("svg", dst, "Native SVG", 1, true, None, 1);
        }
        add("svg", "pdf", "Native SVG → PDF", 1, true, None, 2);

        // 2. Native PDF Engine (Tier 1)
        add("pdf", "pdf", "Native PDF (Split/Merge)", 1, true, None, 2);
        add("pdf", "txt", "Native PDF", 1, true, None, 1);
        add("pdf", "md", "Native PDF", 1, true, None, 1);
        for &img_out in &["png", "jpg", "webp"] {
            let engine_label = if self.externals.pdftoppm.is_some() {
                "Native PDF + Poppler"
            } else {
                "Native PDF (Hayro)"
            };
            add("pdf", img_out, engine_label, 1, true, None, 2);
        }

        // 3. Native Document Engine (Tier 1: MD, HTML, TXT, basic DOCX -> each other, EPUB & PDF)
        for &src in document_engine::DOC_TIER1_INPUTS {
            for &dst in document_engine::DOC_TIER1_OUTPUTS {
                if src != dst {
                    let cost = if src == "docx" || dst == "docx" { 3 } else { 1 };
                    add(src, dst, "Native Document", 1, true, None, cost);
                }
            }
            let pdf_cost = if src == "docx" { 4 } else { 2 };
            add(src, "pdf", "Native Document → PDF", 1, true, None, pdf_cost);
            if matches!(src, "md" | "html" | "txt") {
                add(src, "epub", "Native E-Book", 1, true, None, 2);
            }
        }

        // 4. Native EPUB E-Book Engine (Tier 1)
        for &dst in &["md", "html", "txt", "pdf"] {
            add("epub", dst, "Native E-Book", 1, true, None, 2);
        }

        // 5. Native Subtitle Engine (Tier 1: SRT, VTT, ASS <-> TXT)
        for &src in subtitle_engine::SUBTITLE_INPUTS {
            for &dst in subtitle_engine::SUBTITLE_OUTPUTS {
                if src != dst {
                    add(src, dst, "Native Subtitle", 1, true, None, 1);
                }
            }
        }

        // 6. Native Archive Engine (Tier 1: ZIP / CBZ)
        for &arch in &["zip", "cbz"] {
            add(arch, "extract", "Native Archive", 1, true, None, 1);
            add(arch, "pdf", "Native Archive → PDF", 1, true, None, 2);
        }

        // 7. Native Data Engine (Tier 1)
        for &src in data_engine::DATA_INPUT_EXTS {
            for &dst in data_engine::DATA_FORMATS {
                if src != dst {
                    add(src, dst, "Native Data", 1, true, None, 1);
                }
            }
        }

        // 8. Tier 2: Pandoc
        let has_pandoc = self.externals.pandoc.is_some();
        for &src in PANDOC_INPUTS {
            for &dst in PANDOC_OUTPUTS {
                if src != dst {
                    add(
                        src,
                        dst,
                        "Pandoc",
                        2,
                        has_pandoc,
                        if has_pandoc { None } else { Some("pandoc") },
                        2,
                    );
                }
            }
        }

        // 9. Tier 2: LibreOffice Headless
        let has_lo = self.externals.libreoffice.is_some();
        for &src in LIBREOFFICE_INPUTS {
            for &dst in LIBREOFFICE_OUTPUTS {
                if src != dst && is_valid_libreoffice_pair(src, dst) {
                    add(
                        src,
                        dst,
                        "LibreOffice",
                        2,
                        has_lo,
                        if has_lo { None } else { Some("libreoffice") },
                        2,
                    );
                }
            }
        }

        g
    }

    pub fn convert_batch(
        &self,
        files: &[String],
        target_format: &str,
        options: &ConversionOptions,
    ) -> BatchConversionSummary {
        let cancel = AtomicBool::new(false);
        self.convert_batch_cancellable(files, target_format, options, &cancel)
    }

    pub fn convert_batch_cancellable(
        &self,
        files: &[String],
        target_format: &str,
        options: &ConversionOptions,
        cancel_flag: &AtomicBool,
    ) -> BatchConversionSummary {
        let batch_start = Instant::now();
        let dst = normalize_ext(target_format);

        if files.is_empty() {
            return BatchConversionSummary {
                total: 0,
                succeeded: 0,
                failed: 0,
                cancelled: false,
                total_input_bytes: 0,
                total_output_bytes: 0,
                total_duration_ms: 0,
                results: vec![],
            };
        }

        // Special multi-file pack into single ZIP archive
        if dst == "zip" {
            let paths: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
            let input_bytes: u64 = paths
                .iter()
                .map(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
                .sum();
            let first = &paths[0];
            let out_path = resolve_output_path(
                first,
                "zip",
                options,
                if paths.len() > 1 { Some("_archive") } else { None },
            );
            let item_start = Instant::now();
            let res = archive_engine::pack_files_to_zip(&paths, &out_path);
            let duration_ms = item_start.elapsed().as_millis() as u64;
            let (success, error, out_bytes, out_paths) = match res {
                Ok(()) => {
                    let ob = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
                    (true, None, ob, vec![out_path.display().to_string()])
                }
                Err(e) => (false, Some(e.to_string()), 0, vec![]),
            };
            let item = ConversionItemResult {
                source_path: if files.len() == 1 {
                    files[0].clone()
                } else {
                    format!("{} files packed", files.len())
                },
                output_paths: out_paths,
                target_format: dst,
                engine_used: "Native Archive (ZIP)".into(),
                success,
                error,
                warnings: vec![],
                input_bytes,
                output_bytes: out_bytes,
                duration_ms,
            };
            return BatchConversionSummary {
                total: 1,
                succeeded: if success { 1 } else { 0 },
                failed: if success { 0 } else { 1 },
                cancelled: false,
                total_input_bytes: input_bytes,
                total_output_bytes: out_bytes,
                total_duration_ms: batch_start.elapsed().as_millis() as u64,
                results: vec![item],
            };
        }

        // Special merged-output workflows (Images -> 1 PDF, or multiple PDFs -> 1 Merged PDF)
        if options.merge_output && dst == "pdf" && files.len() > 1 {
            let paths: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
            let all_images = paths.iter().all(|p| {
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(normalize_ext)
                    .unwrap_or_default();
                image_engine::is_raster_ext(&ext) || ext == "svg"
            });
            let all_pdfs = paths.iter().all(|p| {
                p.extension()
                    .and_then(|e| e.to_str())
                    .map(normalize_ext)
                    .as_deref()
                    == Some("pdf")
            });

            if all_images || all_pdfs {
                let input_bytes: u64 = paths
                    .iter()
                    .map(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
                    .sum();
                let first = &paths[0];
                let out_path = resolve_output_path(
                    first,
                    "pdf",
                    options,
                    Some(if all_pdfs { "_merged" } else { "_combined" }),
                );
                let item_start = Instant::now();
                let res = if all_images {
                    pdf_engine::images_to_pdf(&paths, &out_path, options)
                } else {
                    pdf_engine::merge_pdfs(&paths, &out_path)
                };
                let duration_ms = item_start.elapsed().as_millis() as u64;
                let (success, error, out_bytes, out_paths) = match res {
                    Ok(()) => {
                        let ob = fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
                        (true, None, ob, vec![out_path.display().to_string()])
                    }
                    Err(e) => (false, Some(e.to_string()), 0, vec![]),
                };
                let item = ConversionItemResult {
                    source_path: format!("{} files combined", files.len()),
                    output_paths: out_paths,
                    target_format: dst,
                    engine_used: if all_images {
                        "Native PDF (Combine Images)".into()
                    } else {
                        "Native PDF (Merge)".into()
                    },
                    success,
                    error,
                    warnings: vec![],
                    input_bytes,
                    output_bytes: out_bytes,
                    duration_ms,
                };
                return BatchConversionSummary {
                    total: 1,
                    succeeded: if success { 1 } else { 0 },
                    failed: if success { 0 } else { 1 },
                    cancelled: false,
                    total_input_bytes: input_bytes,
                    total_output_bytes: out_bytes,
                    total_duration_ms: batch_start.elapsed().as_millis() as u64,
                    results: vec![item],
                };
            }
        }

        // Parallel per-file conversion using Rayon with cancellation checks
        let results: Vec<ConversionItemResult> = files
            .par_iter()
            .map(|file_str| {
                if cancel_flag.load(Ordering::Relaxed) {
                    return ConversionItemResult {
                        source_path: file_str.clone(),
                        output_paths: vec![],
                        target_format: dst.clone(),
                        engine_used: "Cancelled".into(),
                        success: false,
                        error: Some("Conversion cancelled by user.".into()),
                        warnings: vec![],
                        input_bytes: 0,
                        output_bytes: 0,
                        duration_ms: 0,
                    };
                }
                self.convert_single(Path::new(file_str), &dst, options)
            })
            .collect();

        let cancelled = cancel_flag.load(Ordering::Relaxed);
        let succeeded = results.iter().filter(|r| r.success).count();
        let failed = results.len() - succeeded;
        let total_input_bytes = results.iter().map(|r| r.input_bytes).sum();
        let total_output_bytes = results.iter().map(|r| r.output_bytes).sum();

        BatchConversionSummary {
            total: results.len(),
            succeeded,
            failed,
            cancelled,
            total_input_bytes,
            total_output_bytes,
            total_duration_ms: batch_start.elapsed().as_millis() as u64,
            results,
        }
    }

    pub fn convert_single(
        &self,
        input_path: &Path,
        target_ext: &str,
        options: &ConversionOptions,
    ) -> ConversionItemResult {
        let start = Instant::now();
        let dst = normalize_ext(target_ext);
        let input_bytes = fs::metadata(input_path).map(|m| m.len()).unwrap_or(0);

        let src = input_path
            .extension()
            .and_then(|e| e.to_str())
            .map(normalize_ext)
            .unwrap_or_default();

        let outcome = self.execute_conversion(input_path, &src, &dst, options);
        let duration_ms = start.elapsed().as_millis() as u64;

        match outcome {
            Ok((engine_used, mut output_paths, mut warnings)) => {
                // Safe "Replace Original" via OS Recycle Bin / Trash (only for single-file output)
                if options.replace_original && output_paths.len() == 1 && output_paths[0].is_file()
                {
                    if let Err(reason) = apply_safe_replace_via_trash(input_path, &mut output_paths[0])
                    {
                        warnings.push(format!(
                            "Kept original file because moving it to Trash failed: {}",
                            reason
                        ));
                    }
                }

                let output_bytes: u64 = output_paths
                    .iter()
                    .map(|p| fs::metadata(p).map(|m| m.len()).unwrap_or(0))
                    .sum();
                ConversionItemResult {
                    source_path: input_path.display().to_string(),
                    output_paths: output_paths
                        .into_iter()
                        .map(|p| p.display().to_string())
                        .collect(),
                    target_format: dst,
                    engine_used,
                    success: true,
                    error: None,
                    warnings,
                    input_bytes,
                    output_bytes,
                    duration_ms,
                }
            }
            Err(err) => ConversionItemResult {
                source_path: input_path.display().to_string(),
                output_paths: vec![],
                target_format: dst,
                engine_used: "None".into(),
                success: false,
                error: Some(err.to_string()),
                warnings: vec![],
                input_bytes,
                output_bytes: 0,
                duration_ms,
            },
        }
    }

    fn execute_conversion(
        &self,
        input_path: &Path,
        src: &str,
        dst: &str,
        options: &ConversionOptions,
    ) -> Result<(String, Vec<PathBuf>, Vec<String>)> {
        if !input_path.is_file() {
            return Err(anyhow!("Input file not found: {:?}", input_path));
        }

        // 1. Raster / SVG -> Raster
        if image_engine::can_convert_image(src, dst) {
            let suffix = if src == dst { Some("_optimized") } else { None };
            let out = resolve_output_path(input_path, dst, options, suffix);
            let warnings = image_engine::convert_image(input_path, &out, dst, options)?;
            let eng = if src == "svg" {
                "Native SVG Engine"
            } else {
                "Native Image Engine"
            };
            return Ok((eng.to_string(), vec![out], warnings));
        }

        // 2. Raster / SVG -> PDF
        if (image_engine::is_raster_ext(src) || src == "svg") && dst == "pdf" {
            let out = resolve_output_path(input_path, "pdf", options, None);
            pdf_engine::images_to_pdf(&[input_path.to_path_buf()], &out, options)?;
            return Ok(("Native PDF Engine".into(), vec![out], vec![]));
        }

        // 3. Subtitles (SRT, VTT, ASS <-> TXT)
        if subtitle_engine::can_convert_subtitle(src, dst) {
            let out = resolve_output_path(input_path, dst, options, None);
            let warnings = subtitle_engine::convert_subtitle(input_path, &out, dst)?;
            return Ok(("Native Subtitle Engine".into(), vec![out], warnings));
        }

        // 4. Archives (ZIP / CBZ -> Extract or PDF)
        if matches!(src, "zip" | "cbz") {
            if dst == "extract" {
                let out_dir = resolve_output_dir(input_path, options)?;
                let extracted_folder = archive_engine::extract_zip_archive(input_path, &out_dir)?;
                return Ok((
                    "Native Archive Engine".into(),
                    vec![extracted_folder],
                    vec![],
                ));
            }
            if dst == "pdf" {
                let out = resolve_output_path(input_path, "pdf", options, None);
                archive_engine::zip_images_to_pdf(input_path, &out, options)?;
                return Ok(("Native Archive → PDF".into(), vec![out], vec![]));
            }
        }

        // 5. PDF workflows
        if src == "pdf" {
            match dst {
                "pdf" => {
                    let out_dir = resolve_output_dir(input_path, options)?;
                    let stem = input_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("document");
                    let outs =
                        pdf_engine::split_or_extract_pdf(input_path, &out_dir, stem, options)?;
                    return Ok(("Native PDF (Split/Extract)".into(), outs, vec![]));
                }
                "txt" | "md" => {
                    let out = resolve_output_path(input_path, dst, options, None);
                    pdf_engine::pdf_to_text(input_path, &out, dst == "md")?;
                    return Ok(("Native PDF Engine".into(), vec![out], vec![]));
                }
                "png" | "jpg" | "webp" => {
                    let out_dir = resolve_output_dir(input_path, options)?;
                    let stem = input_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("page");
                    let outs = pdf_engine::pdf_to_images(input_path, &out_dir, stem, dst, options)?;
                    let eng = if self.externals.pdftoppm.is_some() {
                        "Poppler + Native Image"
                    } else {
                        "Native PDF (Hayro)"
                    };
                    return Ok((eng.into(), outs, vec![]));
                }
                _ => {}
            }
        }

        // 6. Structured Data (CSV, JSON, YAML, TOML, XLSX, XLS, ODS)
        if data_engine::can_convert_data(src, dst) {
            let out = resolve_output_path(input_path, dst, options, None);
            data_engine::convert_data(input_path, &out, dst, options)?;
            return Ok(("Native Data Engine".into(), vec![out], vec![]));
        }

        // 7. High-fidelity LibreOffice for Office -> PDF / Office when installed
        if is_valid_libreoffice_pair(src, dst) {
            if let Some(ref lo) = self.externals.libreoffice {
                if matches!(
                    src,
                    "docx" | "doc" | "pptx" | "ppt" | "xlsx" | "xls" | "odt" | "ods" | "odp" | "rtf"
                ) {
                    let out = resolve_output_path(input_path, dst, options, None);
                    external_engines::convert_with_libreoffice(&lo.path, input_path, &out, dst)?;
                    return Ok(("LibreOffice Headless".into(), vec![out], vec![]));
                }
            }
        }

        // 8. High-fidelity Pandoc for rich markup/epub/docx/odt/rtf when installed
        if PANDOC_INPUTS.contains(&src) && PANDOC_OUTPUTS.contains(&dst) {
            if let Some(ref pan) = self.externals.pandoc {
                if src != "md" || dst != "html" {
                    let out = resolve_output_path(input_path, dst, options, None);
                    external_engines::convert_with_pandoc(&pan.path, input_path, &out, dst)?;
                    return Ok(("Pandoc".into(), vec![out], vec![]));
                }
            }
        }

        // 9. Native Tier 1 E-Book Engine (EPUB <-> MD, HTML, TXT, PDF)
        if ebook_engine::can_convert_ebook_tier1(src, dst) {
            let out = resolve_output_path(input_path, dst, options, None);
            ebook_engine::convert_ebook_tier1(input_path, &out, dst)?;
            return Ok(("Native E-Book Engine".into(), vec![out], vec![]));
        }
        if src == "epub" && dst == "pdf" {
            let out = resolve_output_path(input_path, "pdf", options, None);
            let lines = ebook_engine::extract_epub_lines_for_pdf(input_path)?;
            let title = input_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Book");
            pdf_engine::lines_to_pdf(&lines, title, &out)?;
            return Ok((
                "Native E-Book → PDF".into(),
                vec![out],
                vec!["EPUB → PDF uses clean text layout; complex CSS styles are simplified.".into()],
            ));
        }

        // 10. Tier 1 Native Document Engine (MD, HTML, TXT, basic DOCX)
        if document_engine::can_convert_doc_tier1(src, dst) {
            let out = resolve_output_path(input_path, dst, options, None);
            document_engine::convert_document_tier1(input_path, &out, dst)?;
            let mut warnings = Vec::new();
            if src == "docx" || dst == "docx" {
                warnings.push(
                    "Converted via built-in lightweight DOCX engine; install Pandoc or LibreOffice in Local Engines for rich styles/tables.".into(),
                );
            }
            return Ok(("Native Document Engine".into(), vec![out], warnings));
        }

        // 11. Tier 1 Text/Markdown/HTML/DOCX -> PDF
        if matches!(src, "txt" | "md" | "html" | "docx") && dst == "pdf" {
            let out = resolve_output_path(input_path, "pdf", options, None);
            let lines = document_engine::extract_plain_lines_for_pdf(input_path)?;
            let title = input_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Document");
            pdf_engine::lines_to_pdf(&lines, title, &out)?;
            let mut warnings = Vec::new();
            if src == "docx" {
                warnings.push(
                    "DOCX → PDF used built-in plain text layout because LibreOffice is not installed. Install LibreOffice in Local Engines for exact Office formatting.".into(),
                );
            }
            return Ok(("Native Document → PDF".into(), vec![out], warnings));
        }

        // 12. Automatic 2-hop Pipeline: Office -> PDF (LibreOffice) -> PNG/JPG/WebP
        if is_valid_libreoffice_pair(src, "pdf") && matches!(dst, "png" | "jpg" | "webp") {
            if let Some(ref lo) = self.externals.libreoffice {
                let work = external_engines::create_short_staging_dir("hop")?;
                let tmp_pdf = work.join("hop.pdf");
                external_engines::convert_with_libreoffice(&lo.path, input_path, &tmp_pdf, "pdf")?;
                let out_dir = resolve_output_dir(input_path, options)?;
                let stem = input_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("document");
                let outs = pdf_engine::pdf_to_images(&tmp_pdf, &out_dir, stem, dst, options);
                let _ = fs::remove_dir_all(&work);
                return Ok(("LibreOffice → PDF Rasterizer (2-Hop)".into(), outs?, vec![]));
            }
            return Err(anyhow!(
                "Converting .{} to .{} requires LibreOffice (see Local Engines for 1-line install).",
                src,
                dst
            ));
        }

        if is_valid_libreoffice_pair(src, dst) {
            return Err(anyhow!(
                "Converting .{} to .{} requires LibreOffice (Tier 2). Open Local Engines to install.",
                src,
                dst
            ));
        }
        if PANDOC_INPUTS.contains(&src) && PANDOC_OUTPUTS.contains(&dst) {
            return Err(anyhow!(
                "Converting .{} to .{} requires Pandoc (Tier 2). Open Local Engines to install.",
                src,
                dst
            ));
        }

        Err(anyhow!(
            "No conversion path available from .{} to .{}",
            src,
            dst
        ))
    }
}

/// Safely replaces original file by moving source to OS Recycle Bin / Trash first.
fn apply_safe_replace_via_trash(source: &Path, output: &mut PathBuf) -> Result<()> {
    if source == output.as_path() {
        return Ok(());
    }
    let src_ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let dst_ext = output
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();

    // Move original cleanly to OS Recycle Bin / Trash (never permanent rm!)
    trash::delete(source).map_err(|e| anyhow!("{}", e))?;

    // If same format (e.g. PNG -> optimized PNG with _optimized suffix), rename into original filename
    if src_ext == dst_ext && source.parent() == output.parent() {
        if fs::rename(&output, source).is_ok() {
            *output = source.to_path_buf();
        }
    }
    Ok(())
}

fn is_valid_libreoffice_pair(src: &str, dst: &str) -> bool {
    if !LIBREOFFICE_INPUTS.contains(&src) || !LIBREOFFICE_OUTPUTS.contains(&dst) {
        return false;
    }
    if dst == "pdf" {
        return true;
    }
    match src {
        "docx" | "doc" | "odt" | "rtf" | "html" | "txt" => {
            matches!(dst, "docx" | "odt" | "html" | "txt")
        }
        "xlsx" | "xls" | "ods" => matches!(dst, "xlsx" | "ods" | "html"),
        "pptx" | "ppt" | "odp" => matches!(dst, "pptx" | "odp"),
        _ => false,
    }
}

fn recommended_targets_for(src: &str) -> HashSet<&'static str> {
    match src {
        "png" => ["webp", "jpg", "pdf", "ico"].into_iter().collect(),
        "jpg" => ["webp", "png", "pdf"].into_iter().collect(),
        "webp" => ["png", "jpg", "pdf"].into_iter().collect(),
        "svg" => ["png", "webp", "ico", "pdf"].into_iter().collect(),
        "gif" | "bmp" | "tiff" | "ico" | "qoi" => {
            ["png", "webp", "jpg", "pdf"].into_iter().collect()
        }
        "pdf" => ["png", "txt", "md", "pdf"].into_iter().collect(),
        "md" => ["pdf", "html", "docx", "epub"].into_iter().collect(),
        "html" => ["pdf", "md", "txt", "epub"].into_iter().collect(),
        "txt" => ["pdf", "md", "html", "docx"].into_iter().collect(),
        "epub" => ["md", "html", "txt", "pdf"].into_iter().collect(),
        "srt" => ["vtt", "ass", "txt"].into_iter().collect(),
        "vtt" => ["srt", "ass", "txt"].into_iter().collect(),
        "ass" => ["srt", "vtt", "txt"].into_iter().collect(),
        "zip" | "cbz" => ["extract", "pdf"].into_iter().collect(),
        "docx" | "doc" | "odt" | "rtf" => ["pdf", "md", "html", "txt"].into_iter().collect(),
        "pptx" | "ppt" | "odp" => ["pdf", "png"].into_iter().collect(),
        "csv" => ["xlsx", "json", "yaml"].into_iter().collect(),
        "xlsx" | "xls" | "ods" => ["csv", "json", "pdf", "yaml"].into_iter().collect(),
        "json" => ["yaml", "csv", "xlsx", "toml"].into_iter().collect(),
        "yaml" => ["json", "toml", "csv"].into_iter().collect(),
        "toml" => ["json", "yaml"].into_iter().collect(),
        _ => HashSet::new(),
    }
}

fn format_display_label(src: &str, dst: &str) -> String {
    if src == "pdf" && dst == "pdf" {
        return "Split / Extract PDF".to_string();
    }
    if dst == "extract" {
        return "Extract Folder".to_string();
    }
    if src == dst && matches!(classify_extension(src), FileCategory::Image) {
        return format!("Optimize {}", dst.to_uppercase());
    }
    dst.to_uppercase()
}

pub fn resolve_output_dir(input_path: &Path, options: &ConversionOptions) -> Result<PathBuf> {
    let dir = match options.output_dir {
        Some(ref custom) if !custom.trim().is_empty() => PathBuf::from(custom),
        _ => input_path
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn resolve_output_path(
    input_path: &Path,
    target_ext: &str,
    options: &ConversionOptions,
    default_suffix: Option<&str>,
) -> PathBuf {
    let dir = resolve_output_dir(input_path, options).unwrap_or_else(|_| PathBuf::from("."));
    let stem = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("converted");
    let suffix = options
        .filename_suffix
        .as_deref()
        .filter(|s| !s.is_empty())
        .or(default_suffix)
        .unwrap_or("");

    let base_candidate = dir.join(format!("{}{}.{}", stem, suffix, target_ext));
    if options.overwrite || !base_candidate.exists() {
        return base_candidate;
    }

    for counter in 1..10_000 {
        let candidate = dir.join(format!("{}{}_{}.{}", stem, suffix, counter, target_ext));
        if !candidate.exists() {
            return candidate;
        }
    }
    base_candidate
}
