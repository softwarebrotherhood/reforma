use crate::engines::image_engine::{flatten_to_rgb, load_image_or_svg, save_dynamic_image};
use crate::types::{normalize_ext, ConversionOptions};
use anyhow::{anyhow, Context, Result};
use image::codecs::jpeg::JpegEncoder;
use image::DynamicImage;
use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Bookmark, Document, Object, ObjectId, Stream};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Converts one or more raster/SVG images into a single clean PDF (one image per page).
pub fn images_to_pdf(
    image_paths: &[PathBuf],
    output_path: &Path,
    options: &ConversionOptions,
) -> Result<()> {
    if image_paths.is_empty() {
        return Err(anyhow!("No images provided for PDF creation"));
    }

    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let mut page_ids: Vec<Object> = Vec::new();

    for img_path in image_paths {
        let img = load_image_or_svg(img_path, options)?;
        let rgb = flatten_to_rgb(&img);
        let (img_w, img_h) = rgb.dimensions();

        // Encode RGB image to JPEG bytes for compact, universally compatible PDF /DCTDecode stream
        let mut jpeg_bytes = Vec::new();
        {
            let mut cursor = Cursor::new(&mut jpeg_bytes);
            let mut enc = JpegEncoder::new_with_quality(&mut cursor, options.quality.clamp(50, 98));
            enc.encode_image(&DynamicImage::ImageRgb8(rgb))
                .context("Failed to encode image frame for PDF")?;
        }

        // Choose A4 portrait or landscape to best match the image aspect ratio
        let (page_w, page_h) = if img_w > img_h {
            (841.89_f32, 595.28_f32) // A4 Landscape
        } else {
            (595.28_f32, 841.89_f32) // A4 Portrait
        };

        let margin = 24.0_f32;
        let max_w = page_w - 2.0 * margin;
        let max_h = page_h - 2.0 * margin;
        let scale = (max_w / img_w as f32).min(max_h / img_h as f32);
        let draw_w = img_w as f32 * scale;
        let draw_h = img_h as f32 * scale;
        let offset_x = (page_w - draw_w) / 2.0;
        let offset_y = (page_h - draw_h) / 2.0;

        let image_stream = Stream::new(
            dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => img_w as i64,
                "Height" => img_h as i64,
                "ColorSpace" => "DeviceRGB",
                "BitsPerComponent" => 8,
                "Filter" => "DCTDecode",
                "Length" => jpeg_bytes.len() as i64,
            },
            jpeg_bytes,
        );
        let image_id = doc.add_object(image_stream);

        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new(
                    "cm",
                    vec![
                        draw_w.into(),
                        0.into(),
                        0.into(),
                        draw_h.into(),
                        offset_x.into(),
                        offset_y.into(),
                    ],
                ),
                Operation::new("Do", vec![Object::Name(b"Im0".to_vec())]),
                Operation::new("Q", vec![]),
            ],
        };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode()?));

        let resources_id = doc.add_object(dictionary! {
            "XObject" => dictionary! {
                "Im0" => image_id,
            },
        });

        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), page_w.into(), page_h.into()],
            "Resources" => resources_id,
            "Contents" => content_id,
        });
        page_ids.push(page_id.into());
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.clone(),
        "Count" => page_ids.len() as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.compress();
    doc.save(output_path)
        .with_context(|| format!("Failed to save PDF to {:?}", output_path))?;

    Ok(())
}

/// Renders structured paragraphs `(text, is_heading)` into a clean multi-page A4 PDF using built-in Type1 Helvetica fonts.
pub fn lines_to_pdf(lines: &[(String, bool)], title: &str, output_path: &Path) -> Result<()> {
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();

    let font_regular_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
        "Encoding" => "WinAnsiEncoding",
    });
    let font_bold_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
        "Encoding" => "WinAnsiEncoding",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! {
            "F1" => font_regular_id,
            "F2" => font_bold_id,
        },
    });

    let page_w = 595.28_f32;
    let page_h = 841.89_f32;
    let margin_x = 54.0_f32;
    let top_y = page_h - 58.0;
    let bottom_y = 54.0_f32;

    // Flatten into visual lines: (text, font_key, font_size, line_height)
    let mut visual_lines: Vec<(String, &'static str, f32, f32)> = Vec::new();
    if !title.trim().is_empty() {
        visual_lines.push((sanitize_pdf_latin1(title), "F2", 18.0, 26.0));
        visual_lines.push((String::new(), "F1", 10.5, 10.0));
    }

    for (raw_line, is_heading) in lines {
        let sanitized = sanitize_pdf_latin1(raw_line);
        if sanitized.trim().is_empty() {
            visual_lines.push((String::new(), "F1", 10.5, 10.0));
            continue;
        }
        if *is_heading {
            visual_lines.push((String::new(), "F1", 10.5, 6.0));
            for wrapped in wrap_text(&sanitized, 60) {
                visual_lines.push((wrapped, "F2", 14.0, 20.0));
            }
            visual_lines.push((String::new(), "F1", 10.5, 4.0));
        } else {
            for wrapped in wrap_text(&sanitized, 86) {
                visual_lines.push((wrapped, "F1", 10.5, 15.0));
            }
        }
    }

    if visual_lines.is_empty() {
        visual_lines.push((" ".to_string(), "F1", 10.5, 15.0));
    }

    let mut page_ids: Vec<Object> = Vec::new();
    let mut idx = 0;
    let mut page_num = 1;

    while idx < visual_lines.len() {
        let mut ops: Vec<Operation> = Vec::new();
        let mut y = top_y;

        while idx < visual_lines.len() {
            let (ref txt, font_key, font_size, line_h) = visual_lines[idx];
            if y - line_h < bottom_y && y < top_y {
                break;
            }
            if !txt.is_empty() {
                ops.push(Operation::new("BT", vec![]));
                ops.push(Operation::new(
                    "Tf",
                    vec![Object::Name(font_key.as_bytes().to_vec()), font_size.into()],
                ));
                ops.push(Operation::new("Td", vec![margin_x.into(), y.into()]));
                ops.push(Operation::new(
                    "Tj",
                    vec![Object::string_literal(txt.as_str())],
                ));
                ops.push(Operation::new("ET", vec![]));
            }
            y -= line_h;
            idx += 1;
        }

        // Subtle footer with page number
        let footer = format!("Page {}", page_num);
        ops.push(Operation::new("BT", vec![]));
        ops.push(Operation::new(
            "Tf",
            vec![Object::Name(b"F1".to_vec()), 8.5_f32.into()],
        ));
        ops.push(Operation::new(
            "Td",
            vec![(page_w / 2.0 - 16.0).into(), 28.0_f32.into()],
        ));
        ops.push(Operation::new(
            "Tj",
            vec![Object::string_literal(footer.as_str())],
        ));
        ops.push(Operation::new("ET", vec![]));

        let content = Content { operations: ops };
        let content_id = doc.add_object(Stream::new(dictionary! {}, content.encode()?));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), page_w.into(), page_h.into()],
            "Resources" => resources_id,
            "Contents" => content_id,
        });
        page_ids.push(page_id.into());
        page_num += 1;
    }

    let pages = dictionary! {
        "Type" => "Pages",
        "Kids" => page_ids.clone(),
        "Count" => page_ids.len() as i64,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);
    doc.compress();
    doc.save(output_path)
        .with_context(|| format!("Failed to save text PDF to {:?}", output_path))?;

    Ok(())
}

/// Merges multiple PDF files into a single PDF document cleanly.
pub fn merge_pdfs(pdf_paths: &[PathBuf], output_path: &Path) -> Result<()> {
    if pdf_paths.is_empty() {
        return Err(anyhow!("No PDF files provided to merge"));
    }

    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut document = Document::with_version("1.5");
    let mut pagenum = 1usize;

    for path in pdf_paths {
        let mut doc = Document::load(path)
            .with_context(|| format!("Failed to load PDF {:?}", path))?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        let mut first_page = true;
        for (_, object_id) in doc.get_pages() {
            if first_page {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    let bookmark = Bookmark::new(
                        format!("{} (p.{})", stem, pagenum),
                        [0.0, 0.0, 0.0],
                        0,
                        object_id,
                    );
                    document.add_bookmark(bookmark, None);
                }
                first_page = false;
            }
            if let Ok(obj) = doc.get_object(object_id) {
                documents_pages.insert(object_id, obj.to_owned());
                pagenum += 1;
            }
        }
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects.iter() {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                catalog_object = Some((
                    if let Some((id, _)) = catalog_object {
                        id
                    } else {
                        *object_id
                    },
                    object.clone(),
                ));
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dict) = existing.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        if let Some((id, _)) = pages_object {
                            id
                        } else {
                            *object_id
                        },
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                document.objects.insert(*object_id, object.clone());
            }
        }
    }

    let (pages_id, pages_obj) =
        pages_object.ok_or_else(|| anyhow!("Merged PDFs missing Pages root"))?;
    let (catalog_id, catalog_obj) =
        catalog_object.ok_or_else(|| anyhow!("Merged PDFs missing Catalog root"))?;

    for (object_id, object) in documents_pages.iter() {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_id);
            document
                .objects
                .insert(*object_id, Object::Dictionary(dictionary));
        }
    }

    if let Ok(dictionary) = pages_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Count", documents_pages.len() as u32);
        dictionary.set(
            "Kids",
            documents_pages
                .keys()
                .map(|&id| Object::Reference(id))
                .collect::<Vec<_>>(),
        );
        document
            .objects
            .insert(pages_id, Object::Dictionary(dictionary));
    }

    if let Ok(dictionary) = catalog_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_id);
        dictionary.remove(b"Outlines");
        document
            .objects
            .insert(catalog_id, Object::Dictionary(dictionary));
    }

    document.trailer.set("Root", catalog_id);
    document.max_id = document.objects.len() as u32;
    document.renumber_objects();
    document.adjust_zero_pages();
    if let Some(n) = document.build_outline() {
        if let Ok(Object::Dictionary(ref mut dict)) = document.get_object_mut(catalog_id) {
            dict.set("Outlines", Object::Reference(n));
        }
    }
    document.compress();
    document
        .save(output_path)
        .with_context(|| format!("Failed to write merged PDF to {:?}", output_path))?;

    Ok(())
}

/// Extracts specific pages (via `options.page_range`, e.g. "1-3, 5") OR splits into 1 PDF per page.
pub fn split_or_extract_pdf(
    pdf_path: &Path,
    output_dir: &Path,
    base_stem: &str,
    options: &ConversionOptions,
) -> Result<Vec<PathBuf>> {
    let base_doc =
        Document::load(pdf_path).with_context(|| format!("Failed to load PDF {:?}", pdf_path))?;
    let total_pages = base_doc.get_pages().len() as u32;
    if total_pages == 0 {
        return Err(anyhow!("PDF contains 0 pages"));
    }

    if let Some(ref range_str) = options.page_range {
        let trimmed = range_str.trim();
        if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("all") {
            let keep = parse_page_range(trimmed, total_pages)?;
            let mut extracted = base_doc.clone();
            let to_delete: Vec<u32> = (1..=total_pages).filter(|p| !keep.contains(p)).collect();
            extracted.delete_pages(&to_delete);
            extracted.prune_objects();
            let out_path = output_dir.join(format!("{}_pages.pdf", base_stem));
            extracted.save(&out_path)?;
            return Ok(vec![out_path]);
        }
    }

    // Split into individual single-page PDFs
    let mut outputs = Vec::new();
    for page_num in 1..=total_pages {
        let mut single = base_doc.clone();
        let to_delete: Vec<u32> = (1..=total_pages).filter(|&p| p != page_num).collect();
        single.delete_pages(&to_delete);
        single.prune_objects();
        let out_path = output_dir.join(format!("{}_page_{}.pdf", base_stem, page_num));
        single.save(&out_path)?;
        outputs.push(out_path);
    }

    Ok(outputs)
}

/// Extracts plain text (or Markdown page headings + text) from a PDF.
pub fn pdf_to_text(pdf_path: &Path, output_path: &Path, as_markdown: bool) -> Result<()> {
    let doc =
        Document::load(pdf_path).with_context(|| format!("Failed to load PDF {:?}", pdf_path))?;
    let pages = doc.get_pages();
    let mut output = String::new();

    for (&page_num, _) in &pages {
        let text = doc.extract_text(&[page_num]).unwrap_or_default();
        if as_markdown {
            output.push_str(&format!("## Page {}\n\n{}\n\n", page_num, text.trim()));
        } else {
            if page_num > 1 {
                output.push_str(&format!("\n--- Page {} ---\n\n", page_num));
            }
            output.push_str(text.trim());
            output.push('\n');
        }
    }

    fs::write(output_path, output)?;
    Ok(())
}

/// Rasterizes PDF pages into PNG/JPG/WebP.
/// Strategy:
/// 1. Primary (Tier 1, 100% Pure Rust): `hayro` PDF rasterizer with built-in fonts & CMaps.
/// 2. Secondary (Tier 2 fallback): `pdftoppm` (Poppler) if installed.
/// 3. Tertiary fallback: extract embedded raster XObjects via `lopdf`.
pub fn pdf_to_images(
    pdf_path: &Path,
    output_dir: &Path,
    base_stem: &str,
    target_ext: &str,
    options: &ConversionOptions,
) -> Result<Vec<PathBuf>> {
    let dst = normalize_ext(target_ext);

    // 1. Primary Tier 1: Pure-Rust `hayro` PDF rasterizer (zero external dependencies)
    if let Ok(outputs) = render_pdf_with_hayro(pdf_path, output_dir, base_stem, &dst, options) {
        if !outputs.is_empty() {
            return Ok(outputs);
        }
    }

    // 2. Fallback: Poppler pdftoppm if present on PATH
    if let Some(pdftoppm) = crate::engines::external_engines::find_binary("pdftoppm", &[]) {
        let temp_dir = std::env::temp_dir().join(format!(
            "reforma_pdf_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&temp_dir)?;
        let prefix = temp_dir.join("page");
        let dpi = options.pdf_dpi.clamp(72, 600).to_string();

        let status = std::process::Command::new(&pdftoppm)
            .args(["-png", "-r", &dpi])
            .arg(pdf_path)
            .arg(&prefix)
            .status();

        if let Ok(st) = status {
            if st.success() {
                let mut rendered: Vec<PathBuf> = fs::read_dir(&temp_dir)?
                    .filter_map(|e| e.ok().map(|x| x.path()))
                    .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))
                    .collect();
                rendered.sort();

                if !rendered.is_empty() {
                    let mut outputs = Vec::new();
                    for (idx, png_path) in rendered.iter().enumerate() {
                        let out_name = format!("{}_page_{}.{}", base_stem, idx + 1, dst);
                        let out_path = output_dir.join(out_name);
                        if dst == "png" && options.max_width.is_none() && options.max_height.is_none()
                        {
                            fs::copy(png_path, &out_path)?;
                        } else {
                            let img = image::open(png_path)?;
                            let _ = save_dynamic_image(&img, &out_path, &dst, options)?;
                        }
                        outputs.push(out_path);
                    }
                    let _ = fs::remove_dir_all(&temp_dir);
                    return Ok(outputs);
                }
            }
        }
        let _ = fs::remove_dir_all(&temp_dir);
    }

    // 3. Tertiary fallback: extract embedded raster XObjects via lopdf
    let doc =
        Document::load(pdf_path).with_context(|| format!("Failed to load PDF {:?}", pdf_path))?;
    let mut outputs = Vec::new();
    let mut img_counter = 1usize;

    for (_, page_id) in doc.get_pages() {
        if let Ok(images) = doc.get_page_images(page_id) {
            for pdf_img in images {
                if let Ok(decoded) = image::load_from_memory(pdf_img.content) {
                    let out_path =
                        output_dir.join(format!("{}_img_{}.{}", base_stem, img_counter, dst));
                    let _ = save_dynamic_image(&decoded, &out_path, &dst, options)?;
                    outputs.push(out_path);
                    img_counter += 1;
                }
            }
        }
    }

    if !outputs.is_empty() {
        return Ok(outputs);
    }

    Err(anyhow!(
        "Could not rasterize PDF pages. The PDF may be encrypted or corrupted."
    ))
}

fn render_pdf_with_hayro(
    pdf_path: &Path,
    output_dir: &Path,
    base_stem: &str,
    dst: &str,
    options: &ConversionOptions,
) -> Result<Vec<PathBuf>> {
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::hayro_syntax::Pdf;
    use hayro::vello_cpu::color::palette::css::WHITE;
    use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

    let bytes = fs::read(pdf_path)?;
    let pdf = Pdf::new(bytes).map_err(|e| anyhow!("Hayro PDF parse error: {:?}", e))?;
    let pages = pdf.pages();
    let total_pages = pages.len() as u32;
    if total_pages == 0 {
        return Err(anyhow!("PDF contains no pages"));
    }

    let selected: Option<BTreeSet<u32>> = match options.page_range {
        Some(ref spec) if !spec.trim().is_empty() && !spec.trim().eq_ignore_ascii_case("all") => {
            Some(parse_page_range(spec, total_pages)?)
        }
        _ => None,
    };

    let scale = (options.pdf_dpi.clamp(72, 400) as f32) / 72.0;
    let interpreter_settings = InterpreterSettings::default();
    let render_settings = RenderSettings::default();
    let cache = RenderCache::new();
    let pixmap_settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: WHITE,
    };

    let mut outputs = Vec::new();
    for (idx, page) in pages.iter().enumerate() {
        let page_num = (idx + 1) as u32;
        if let Some(ref keep) = selected {
            if !keep.contains(&page_num) {
                continue;
            }
        }

        let pixmap = render(
            page,
            &cache,
            &interpreter_settings,
            &render_settings,
            &pixmap_settings,
        );
        let png_bytes = pixmap
            .into_png()
            .map_err(|e| anyhow!("Failed to encode PDF page {} to PNG: {:?}", page_num, e))?;

        let out_path = output_dir.join(format!("{}_page_{}.{}", base_stem, page_num, dst));
        if dst == "png" && options.max_width.is_none() && options.max_height.is_none() {
            fs::write(&out_path, &png_bytes)?;
        } else {
            let img = image::load_from_memory(&png_bytes)?;
            let _ = save_dynamic_image(&img, &out_path, dst, options)?;
        }
        outputs.push(out_path);
    }

    Ok(outputs)
}

/// Renders page 1 of a PDF to a base64 PNG data URL for the in-app preview drawer.
pub fn render_pdf_first_page_preview_data_url(pdf_path: &Path) -> Option<String> {
    use base64::Engine as _;
    use hayro::hayro_interpret::InterpreterSettings;
    use hayro::hayro_syntax::Pdf;
    use hayro::vello_cpu::color::palette::css::WHITE;
    use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

    let bytes = fs::read(pdf_path).ok()?;
    let pdf = Pdf::new(bytes).ok()?;
    let first = pdf.pages().first()?;
    let cache = RenderCache::new();
    let pixmap = render(
        first,
        &cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings {
            x_scale: 1.4,
            y_scale: 1.4,
            bg_color: WHITE,
        },
    );
    let png_bytes = pixmap.into_png().ok()?;
    let b64 = base64::engine::general_purpose::STANDARD.encode(&png_bytes);
    Some(format!("data:image/png;base64,{}", b64))
}

pub fn parse_page_range(spec: &str, max_page: u32) -> Result<BTreeSet<u32>> {
    let mut set = BTreeSet::new();
    for part in spec.split(',') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if let Some((a, b)) = token.split_once('-') {
            let start: u32 = a
                .trim()
                .parse()
                .map_err(|_| anyhow!("Invalid page range start: '{}'", a))?;
            let end: u32 = b
                .trim()
                .parse()
                .map_err(|_| anyhow!("Invalid page range end: '{}'", b))?;
            if start == 0 || end == 0 || start > end {
                return Err(anyhow!("Invalid page range '{}'", token));
            }
            for p in start..=end.min(max_page) {
                set.insert(p);
            }
        } else {
            let p: u32 = token
                .parse()
                .map_err(|_| anyhow!("Invalid page number: '{}'", token))?;
            if p >= 1 && p <= max_page {
                set.insert(p);
            }
        }
    }
    if set.is_empty() {
        return Err(anyhow!(
            "Page range '{}' did not match any pages (document has {} pages)",
            spec,
            max_page
        ));
    }
    Ok(set)
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn sanitize_pdf_latin1(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '’' | '‘' => '\'',
            '“' | '”' => '"',
            '—' | '–' => '-',
            '•' => '*',
            '\t' => ' ',
            c if (c as u32) >= 32 && (c as u32) <= 255 => c,
            _ => ' ',
        })
        .collect()
}
