use crate::engines::{image_engine, pdf_engine};
use crate::types::{normalize_ext, ConversionOptions};
use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

/// Packs one or more local files cleanly into a single ZIP archive.
pub fn pack_files_to_zip(files: &[PathBuf], output_path: &Path) -> Result<()> {
    if files.is_empty() {
        return Err(anyhow!("No files provided to pack into ZIP"));
    }

    let out_file = File::create(output_path)
        .with_context(|| format!("Failed to create ZIP archive {:?}", output_path))?;
    let mut zip = ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut used_names: HashSet<String> = HashSet::new();

    for path in files {
        if !path.is_file() {
            continue;
        }
        let base_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        let entry_name = deduplicate_name(&base_name, &mut used_names);

        zip.start_file(&entry_name, opts)?;
        let mut src = File::open(path)?;
        io::copy(&mut src, &mut zip)?;
    }

    zip.finish()?;
    Ok(())
}

/// Safely extracts a ZIP or CBZ archive into a target folder (with Zip-Slip traversal protection).
pub fn extract_zip_archive(zip_path: &Path, output_dir: &Path) -> Result<PathBuf> {
    let file = File::open(zip_path).with_context(|| format!("Failed to open {:?}", zip_path))?;
    let mut archive = ZipArchive::new(file).context("Invalid ZIP/CBZ archive")?;

    let stem = zip_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("extracted");
    let target_root = output_dir.join(format!("{}_extracted", stem));
    fs::create_dir_all(&target_root)?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        // enclosed_name() protects against Zip-Slip (`../../etc/passwd` or absolute paths)
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = target_root.join(&safe_rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut dst = File::create(&out_path)?;
            io::copy(&mut entry, &mut dst)?;
        }
    }

    Ok(target_root)
}

/// Extracts raster images from a ZIP or CBZ archive in sorted order and combines them into one PDF.
pub fn zip_images_to_pdf(
    zip_path: &Path,
    output_path: &Path,
    options: &ConversionOptions,
) -> Result<()> {
    let file = File::open(zip_path).with_context(|| format!("Failed to open {:?}", zip_path))?;
    let mut archive = ZipArchive::new(file).context("Invalid ZIP/CBZ archive")?;

    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_dir = std::env::temp_dir().join(format!("reforma_cbz_{}", unique));
    fs::create_dir_all(&temp_dir)?;

    let mut extracted_images: Vec<(String, PathBuf)> = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let Some(safe_rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let ext = safe_rel
            .extension()
            .and_then(|e| e.to_str())
            .map(normalize_ext)
            .unwrap_or_default();
        if !image_engine::is_raster_ext(&ext) && ext != "svg" {
            continue;
        }
        let sort_key = safe_rel.to_string_lossy().to_ascii_lowercase();
        let flat_path = temp_dir.join(format!("{:05}.{}", i, ext));
        let mut dst = File::create(&flat_path)?;
        io::copy(&mut entry, &mut dst)?;
        extracted_images.push((sort_key, flat_path));
    }

    if extracted_images.is_empty() {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(anyhow!(
            "Archive does not contain any supported image files to combine into PDF."
        ));
    }

    extracted_images.sort_by(|a, b| a.0.cmp(&b.0));
    let ordered_paths: Vec<PathBuf> = extracted_images.into_iter().map(|(_, p)| p).collect();
    let res = pdf_engine::images_to_pdf(&ordered_paths, output_path, options);
    let _ = fs::remove_dir_all(&temp_dir);
    res
}

fn deduplicate_name(name: &str, used: &mut HashSet<String>) -> String {
    if used.insert(name.to_string()) {
        return name.to_string();
    }
    let path = Path::new(name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or(name);
    let ext = path.extension().and_then(|e| e.to_str());
    for i in 1..10_000 {
        let candidate = match ext {
            Some(e) => format!("{}_{}.{}", stem, i, e),
            None => format!("{}_{}", stem, i),
        };
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    name.to_string()
}
