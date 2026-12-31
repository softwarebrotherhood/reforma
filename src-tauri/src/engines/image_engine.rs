use crate::types::{normalize_ext, ConversionOptions};
use anyhow::{anyhow, Context, Result};
use base64::Engine as _;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageEncoder, ImageFormat};
use std::fs::{self, File};
use std::io::{BufWriter, Cursor};
use std::path::Path;

pub const RASTER_INPUTS: &[&str] = &["png", "jpg", "webp", "gif", "bmp", "tiff", "ico", "qoi"];
pub const RASTER_OUTPUTS: &[&str] = &["png", "jpg", "webp", "gif", "bmp", "tiff", "ico", "qoi"];

pub fn is_raster_ext(ext: &str) -> bool {
    let norm = normalize_ext(ext);
    RASTER_INPUTS.contains(&norm.as_str())
}

pub fn can_convert_image(src_ext: &str, dst_ext: &str) -> bool {
    let s = normalize_ext(src_ext);
    let d = normalize_ext(dst_ext);
    if s == "svg" {
        return RASTER_OUTPUTS.contains(&d.as_str());
    }
    RASTER_INPUTS.contains(&s.as_str()) && RASTER_OUTPUTS.contains(&d.as_str())
}

pub fn load_image_or_svg(path: &Path, options: &ConversionOptions) -> Result<DynamicImage> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();

    if ext == "svg" {
        return rasterize_svg(path, options.svg_scale);
    }

    if ext == "ico" {
        let meta = fs::metadata(path)?;
        if meta.len() > 64 * 1024 * 1024 {
            return Err(anyhow!("ICO file exceeds 64 MiB safety limit"));
        }
        let file = File::open(path).with_context(|| format!("Failed to open ICO: {:?}", path))?;
        let icon_dir = ico::IconDir::read(file).context("Failed to decode ICO directory")?;
        let best = icon_dir
            .entries()
            .iter()
            .max_by_key(|e| (e.width() * e.height(), e.is_png(), e.bits_per_pixel()))
            .ok_or_else(|| anyhow!("ICO file contains no image entries"))?;
        let decoded = best.decode().context("Failed to decode ICO frame")?;
        let rgba = image::RgbaImage::from_raw(
            decoded.width(),
            decoded.height(),
            decoded.rgba_data().to_vec(),
        )
        .ok_or_else(|| anyhow!("Failed to construct RGBA buffer from ICO"))?;
        return Ok(DynamicImage::ImageRgba8(rgba));
    }

    image::open(path).with_context(|| format!("Failed to decode image {:?}", path))
}

pub fn rasterize_svg(path: &Path, scale_percent: u32) -> Result<DynamicImage> {
    let svg_data = fs::read(path).with_context(|| format!("Failed to read SVG {:?}", path))?;
    let mut opt = resvg::usvg::Options::default();
    opt.resources_dir = path.parent().map(|p| p.to_path_buf());
    opt.fontdb_mut().load_system_fonts();

    let tree = resvg::usvg::Tree::from_data(&svg_data, &opt)
        .map_err(|e| anyhow!("Invalid SVG document: {}", e))?;

    let scale = (scale_percent.clamp(25, 800) as f32) / 100.0;
    let size = tree.size();
    let width = ((size.width() * scale).ceil() as u32).max(1);
    let height = ((size.height() * scale).ceil() as u32).max(1);

    if (width as u64) * (height as u64) > 100_000_000 {
        return Err(anyhow!("SVG rasterization exceeds 100 MP safety limit"));
    }

    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| anyhow!("Failed to allocate {}x{} pixmap for SVG", width, height))?;

    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let mut rgba = pixmap.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            let af = a as f32 / 255.0;
            px[0] = ((px[0] as f32 / af).min(255.0)) as u8;
            px[1] = ((px[1] as f32 / af).min(255.0)) as u8;
            px[2] = ((px[2] as f32 / af).min(255.0)) as u8;
        }
    }

    let img = image::RgbaImage::from_raw(width, height, rgba)
        .ok_or_else(|| anyhow!("Failed to wrap SVG raster buffer"))?;
    Ok(DynamicImage::ImageRgba8(img))
}

fn apply_resize(img: DynamicImage, options: &ConversionOptions) -> DynamicImage {
    let (w, h) = img.dimensions();
    match (options.max_width, options.max_height) {
        (Some(mw), Some(mh)) if mw > 0 && mh > 0 && (w > mw || h > mh) => {
            img.resize(mw, mh, FilterType::Lanczos3)
        }
        (Some(mw), None) if mw > 0 && w > mw => {
            let target_h = ((h as f64) * (mw as f64 / w as f64)).round().max(1.0) as u32;
            img.resize_exact(mw, target_h, FilterType::Lanczos3)
        }
        (None, Some(mh)) if mh > 0 && h > mh => {
            let target_w = ((w as f64) * (mh as f64 / h as f64)).round().max(1.0) as u32;
            img.resize_exact(target_w, mh, FilterType::Lanczos3)
        }
        _ => img,
    }
}

pub fn save_dynamic_image(
    img: &DynamicImage,
    output_path: &Path,
    target_ext: &str,
    options: &ConversionOptions,
) -> Result<Vec<String>> {
    let target = normalize_ext(target_ext);
    let processed = apply_resize(img.clone(), options);
    let mut warnings = Vec::new();

    // Target-size shrink mode (e.g. fit under 8 MB Discord / 200 KB web)
    if let Some(target_kb) = options.target_size_kb {
        if target_kb > 0 && matches!(target.as_str(), "jpg" | "png" | "webp") {
            let target_bytes = target_kb * 1024;
            let (bytes, note) = encode_to_target_size(&processed, &target, target_bytes, options.quality)?;
            fs::write(output_path, bytes)?;
            if let Some(w) = note {
                warnings.push(w);
            }
            return Ok(warnings);
        }
    }

    match target.as_str() {
        "jpg" => {
            let rgb = flatten_to_rgb(&processed);
            let file = File::create(output_path)?;
            let mut writer = BufWriter::new(file);
            let quality = options.quality.clamp(1, 100);
            let mut enc = JpegEncoder::new_with_quality(&mut writer, quality);
            enc.encode_image(&DynamicImage::ImageRgb8(rgb))
                .context("Failed to encode JPEG")?;
        }
        "png" => {
            let rgba = processed.to_rgba8();
            let file = File::create(output_path)?;
            let writer = BufWriter::new(file);
            let compression = if options.quality >= 90 {
                CompressionType::Best
            } else if options.quality <= 40 {
                CompressionType::Fast
            } else {
                CompressionType::Default
            };
            let enc = PngEncoder::new_with_quality(writer, compression, PngFilter::Adaptive);
            enc.write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                image::ExtendedColorType::Rgba8,
            )
            .context("Failed to encode PNG")?;
        }
        "webp" => {
            processed
                .save_with_format(output_path, ImageFormat::WebP)
                .context("Failed to encode WebP")?;
        }
        "gif" => {
            processed
                .save_with_format(output_path, ImageFormat::Gif)
                .context("Failed to encode GIF")?;
        }
        "bmp" => {
            let rgb = flatten_to_rgb(&processed);
            DynamicImage::ImageRgb8(rgb)
                .save_with_format(output_path, ImageFormat::Bmp)
                .context("Failed to encode BMP")?;
        }
        "tiff" => {
            processed
                .save_with_format(output_path, ImageFormat::Tiff)
                .context("Failed to encode TIFF")?;
        }
        "qoi" => {
            processed
                .save_with_format(output_path, ImageFormat::Qoi)
                .context("Failed to encode QOI")?;
        }
        "ico" => {
            write_multi_size_ico(&processed, output_path)?;
        }
        other => return Err(anyhow!("Unsupported target image format: {}", other)),
    }

    Ok(warnings)
}

fn encode_jpeg_bytes(img: &DynamicImage, quality: u8) -> Result<Vec<u8>> {
    let rgb = flatten_to_rgb(img);
    let mut out = Vec::new();
    let mut cursor = Cursor::new(&mut out);
    let mut enc = JpegEncoder::new_with_quality(&mut cursor, quality.clamp(10, 98));
    enc.encode_image(&DynamicImage::ImageRgb8(rgb))?;
    Ok(out)
}

fn encode_format_bytes(img: &DynamicImage, target: &str) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut cursor = Cursor::new(&mut out);
    let fmt = match target {
        "png" => ImageFormat::Png,
        "webp" => ImageFormat::WebP,
        _ => ImageFormat::Jpeg,
    };
    img.write_to(&mut cursor, fmt)?;
    Ok(out)
}

fn encode_to_target_size(
    img: &DynamicImage,
    target: &str,
    target_bytes: u64,
    start_quality: u8,
) -> Result<(Vec<u8>, Option<String>)> {
    if target == "jpg" {
        // 1. Try full resolution with binary search on JPEG quality (start_quality down to 20)
        let max_q = start_quality.clamp(30, 95);
        let initial = encode_jpeg_bytes(img, max_q)?;
        if initial.len() as u64 <= target_bytes {
            return Ok((initial, None));
        }

        let mut lo = 20u8;
        let mut hi = max_q;
        let mut best_fit: Option<(Vec<u8>, u8)> = None;
        while lo <= hi {
            let mid = lo + (hi - lo) / 2;
            let bytes = encode_jpeg_bytes(img, mid)?;
            if bytes.len() as u64 <= target_bytes {
                best_fit = Some((bytes, mid));
                lo = mid.saturating_add(1);
            } else {
                if mid == 0 {
                    break;
                }
                hi = mid.saturating_sub(1);
            }
        }
        if let Some((bytes, q)) = best_fit {
            return Ok((
                bytes,
                Some(format!("Adjusted JPEG quality to {}% to fit target size.", q)),
            ));
        }

        // 2. Progressively scale down until it fits under target_bytes
        let mut current = img.clone();
        let mut last_bytes = encode_jpeg_bytes(&current, 25)?;
        for _ in 0..8 {
            let (w, h) = current.dimensions();
            if w <= 160 || h <= 160 {
                break;
            }
            let nw = ((w as f32) * 0.8).round().max(64.0) as u32;
            let nh = ((h as f32) * 0.8).round().max(64.0) as u32;
            current = current.resize_exact(nw, nh, FilterType::Lanczos3);
            let bytes = encode_jpeg_bytes(&current, 68)?;
            if bytes.len() as u64 <= target_bytes {
                return Ok((
                    bytes,
                    Some(format!(
                        "Downscaled to {}×{} to fit target size.",
                        nw, nh
                    )),
                ));
            }
            last_bytes = encode_jpeg_bytes(&current, 25)?;
            if last_bytes.len() as u64 <= target_bytes {
                return Ok((
                    last_bytes,
                    Some(format!(
                        "Downscaled to {}×{} (25% quality) to fit target size.",
                        nw, nh
                    )),
                ));
            }
        }
        return Ok((
            last_bytes,
            Some("Could not reach target size without severe quality loss; saved smallest version.".into()),
        ));
    }

    // PNG / WebP: step down dimensions until under target_bytes
    let mut current = img.clone();
    let mut last_bytes = encode_format_bytes(&current, target)?;
    if last_bytes.len() as u64 <= target_bytes {
        return Ok((last_bytes, None));
    }
    for _ in 0..8 {
        let (w, h) = current.dimensions();
        if w <= 160 || h <= 160 {
            break;
        }
        let nw = ((w as f32) * 0.8).round().max(64.0) as u32;
        let nh = ((h as f32) * 0.8).round().max(64.0) as u32;
        current = current.resize_exact(nw, nh, FilterType::Lanczos3);
        last_bytes = encode_format_bytes(&current, target)?;
        if last_bytes.len() as u64 <= target_bytes {
            return Ok((
                last_bytes,
                Some(format!("Downscaled to {}×{} to fit target size.", nw, nh)),
            ));
        }
    }
    Ok((
        last_bytes,
        Some("Saved smallest scaled version; try JPG for tighter size targets.".into()),
    ))
}

pub fn convert_image(
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
    options: &ConversionOptions,
) -> Result<Vec<String>> {
    let src_ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let img = load_image_or_svg(input_path, options)?;
    let mut warnings = save_dynamic_image(&img, output_path, target_ext, options)?;
    if src_ext == "gif" && normalize_ext(target_ext) != "gif" {
        warnings.push("Animated GIF inputs convert using the first static frame.".to_string());
    }
    Ok(warnings)
}

pub fn flatten_to_rgb(img: &DynamicImage) -> image::RgbImage {
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = image::RgbImage::new(w, h);
    for (x, y, px) in rgba.enumerate_pixels() {
        let a = px[3] as f32 / 255.0;
        let inv = 1.0 - a;
        let r = (px[0] as f32 * a + 255.0 * inv).round() as u8;
        let g = (px[1] as f32 * a + 255.0 * inv).round() as u8;
        let b = (px[2] as f32 * a + 255.0 * inv).round() as u8;
        rgb.put_pixel(x, y, image::Rgb([r, g, b]));
    }
    rgb
}

fn write_multi_size_ico(img: &DynamicImage, output_path: &Path) -> Result<()> {
    let (w, h) = img.dimensions();
    let max_dim = w.max(h);
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);

    let candidate_sizes: &[u32] = &[16, 32, 48, 64, 128, 256];
    let mut sizes: Vec<u32> = candidate_sizes
        .iter()
        .copied()
        .filter(|&s| s <= max_dim || s <= 32)
        .collect();
    if sizes.is_empty() {
        sizes.push(32);
    }

    for sz in sizes {
        let resized = img.resize_exact(sz, sz, FilterType::Lanczos3).to_rgba8();
        let icon_img = ico::IconImage::from_rgba_data(sz, sz, resized.into_raw());
        let entry = ico::IconDirEntry::encode(&icon_img)
            .with_context(|| format!("Failed to encode {}x{} ICO entry", sz, sz))?;
        icon_dir.add_entry(entry);
    }

    let file = File::create(output_path)?;
    icon_dir.write(file).context("Failed to write ICO file")?;
    Ok(())
}

/// Generates a compact base64 PNG thumbnail for the list preview.
pub fn generate_thumbnail_data_url(path: &Path) -> Option<String> {
    generate_preview_image_data_url(path, 96)
}

pub fn generate_preview_image_data_url(path: &Path, max_dim: u32) -> Option<String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)?;
    if !is_raster_ext(&ext) && ext != "svg" {
        return None;
    }

    let opts = ConversionOptions {
        svg_scale: if max_dim > 200 { 200 } else { 100 },
        ..Default::default()
    };
    let img = load_image_or_svg(path, &opts).ok()?;
    let thumb = img.thumbnail(max_dim, max_dim);
    let mut buf = Cursor::new(Vec::new());
    thumb.write_to(&mut buf, ImageFormat::Png).ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
    Some(format!("data:image/png;base64,{}", b64))
}
