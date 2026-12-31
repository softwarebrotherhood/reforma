use crate::engines::document_engine;
use crate::types::normalize_ext;
use anyhow::{anyhow, Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

pub fn can_convert_ebook_tier1(src_ext: &str, dst_ext: &str) -> bool {
    let s = normalize_ext(src_ext);
    let d = normalize_ext(dst_ext);
    (s == "epub" && matches!(d.as_str(), "md" | "html" | "txt"))
        || (matches!(s.as_str(), "md" | "html" | "txt") && d == "epub")
}

pub fn convert_ebook_tier1(input_path: &Path, output_path: &Path, target_ext: &str) -> Result<()> {
    let src = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let dst = normalize_ext(target_ext);
    let title = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Book");

    if src == "epub" {
        let chapters_html = read_epub_chapters_html(input_path)?;
        let combined_html = chapters_html.join("\n<hr/>\n");
        match dst.as_str() {
            "html" => {
                let doc = format!(
                    "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"UTF-8\"/><title>{}</title></head><body>{}</body></html>",
                    escape_xml(title),
                    combined_html
                );
                fs::write(output_path, doc)?;
            }
            "txt" | "md" => {
                let text = html2text::from_read(combined_html.as_bytes(), 100)
                    .context("Failed to extract text from EPUB")?;
                fs::write(output_path, text)?;
            }
            other => return Err(anyhow!("Unsupported EPUB target .{}", other)),
        }
        return Ok(());
    }

    if dst == "epub" {
        let raw = fs::read_to_string(input_path)?;
        let body_xhtml = match src.as_str() {
            "md" => document_engine::markdown_to_body_html(&raw),
            "html" => extract_html_body(&raw),
            "txt" => raw
                .split("\n\n")
                .map(|p| format!("<p>{}</p>", escape_xml(p).replace('\n', "<br/>")))
                .collect::<Vec<_>>()
                .join("\n"),
            other => return Err(anyhow!("Unsupported EPUB source .{}", other)),
        };
        write_simple_epub(output_path, title, &body_xhtml)?;
        return Ok(());
    }

    Err(anyhow!("Unsupported ebook conversion .{} -> .{}", src, dst))
}

pub fn extract_epub_lines_for_pdf(input_path: &Path) -> Result<Vec<(String, bool)>> {
    let chapters_html = read_epub_chapters_html(input_path)?;
    let combined_html = chapters_html.join("\n<hr/>\n");
    let text = html2text::from_read(combined_html.as_bytes(), 92)?;
    Ok(text.lines().map(|l| (l.to_string(), false)).collect())
}

fn read_epub_chapters_html(path: &Path) -> Result<Vec<String>> {
    let file = File::open(path).with_context(|| format!("Failed to open EPUB {:?}", path))?;
    let mut archive = ZipArchive::new(file).context("Invalid EPUB archive")?;

    // Try locating OPF manifest via META-INF/container.xml
    let mut ordered_paths: Vec<String> = Vec::new();
    let opf_path_opt = {
        let mut container_xml = String::new();
        if let Ok(mut container) = archive.by_name("META-INF/container.xml") {
            let _ = container.read_to_string(&mut container_xml);
        }
        if container_xml.is_empty() {
            None
        } else {
            parse_container_rootfile(&container_xml)
        }
    };

    if let Some(opf_path) = opf_path_opt {
        let opf_dir = opf_path
            .rsplit_once('/')
            .map(|(d, _)| format!("{}/", d))
            .unwrap_or_default();
        let mut opf_xml = String::new();
        if let Ok(mut opf_entry) = archive.by_name(&opf_path) {
            let _ = opf_entry.read_to_string(&mut opf_xml);
        }
        if !opf_xml.is_empty() {
            for href in parse_opf_spine_hrefs(&opf_xml) {
                ordered_paths.push(format!("{}{}", opf_dir, href.trim_start_matches('/')));
            }
        }
    }

    // Fallback: collect all xhtml/html entries in sorted order
    if ordered_paths.is_empty() {
        for i in 0..archive.len() {
            if let Ok(entry) = archive.by_index(i) {
                let name = entry.name().to_string();
                let lower = name.to_ascii_lowercase();
                if (lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm"))
                    && !lower.contains("nav.")
                    && !lower.contains("toc.")
                {
                    ordered_paths.push(name);
                }
            }
        }
        ordered_paths.sort();
    }

    let mut chapters = Vec::new();
    for entry_path in ordered_paths {
        if let Ok(mut entry) = archive.by_name(&entry_path) {
            let mut html = String::new();
            if entry.read_to_string(&mut html).is_ok() {
                let body = extract_html_body(&html);
                if !body.trim().is_empty() {
                    chapters.push(body);
                }
            }
        }
    }

    if chapters.is_empty() {
        return Err(anyhow!("EPUB contains no readable XHTML chapters"));
    }
    Ok(chapters)
}

fn parse_container_rootfile(xml: &str) -> Option<String> {
    let mut reader = XmlReader::from_str(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref().ends_with(b"rootfile") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"full-path" {
                            if let Ok(v) = attr.unescape_value() {
                                return Some(v.to_string());
                            }
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

fn parse_opf_spine_hrefs(opf_xml: &str) -> Vec<String> {
    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut spine_ids: Vec<String> = Vec::new();
    let mut reader = XmlReader::from_str(opf_xml);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                if name.as_ref().ends_with(b"item") {
                    let mut id = None;
                    let mut href = None;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => id = attr.unescape_value().ok().map(|s| s.to_string()),
                            b"href" => href = attr.unescape_value().ok().map(|s| s.to_string()),
                            _ => {}
                        }
                    }
                    if let (Some(i), Some(h)) = (id, href) {
                        manifest.insert(i, h);
                    }
                } else if name.as_ref().ends_with(b"itemref") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref" {
                            if let Ok(v) = attr.unescape_value() {
                                spine_ids.push(v.to_string());
                            }
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    spine_ids
        .into_iter()
        .filter_map(|id| manifest.get(&id).cloned())
        .collect()
}

fn write_simple_epub(output_path: &Path, title: &str, body_html: &str) -> Result<()> {
    let file = File::create(output_path)?;
    let mut zip = ZipWriter::new(file);

    // EPUB spec requires `mimetype` as first entry, uncompressed (`Stored`)
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    zip.start_file("mimetype", stored)?;
    zip.write_all(b"application/epub+zip")?;

    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zip.start_file("META-INF/container.xml", deflated)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )?;

    let safe_title = escape_xml(title);
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:reforma-book</dc:identifier>
    <dc:title>{safe_title}</dc:title>
    <dc:language>en</dc:language>
    <dc:creator>Reforma (SoftwareBrotherHood)</dc:creator>
    <meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
  </spine>
</package>"#
    );
    zip.start_file("OEBPS/content.opf", deflated)?;
    zip.write_all(opf.as_bytes())?;

    let nav = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>{safe_title}</title></head>
<body>
  <nav epub:type="toc">
    <h1>Contents</h1>
    <ol><li><a href="chapter1.xhtml">{safe_title}</a></li></ol>
  </nav>
</body>
</html>"#
    );
    zip.start_file("OEBPS/nav.xhtml", deflated)?;
    zip.write_all(nav.as_bytes())?;

    let chapter = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml">
<head>
  <title>{safe_title}</title>
  <style>body {{ font-family: serif; line-height: 1.6; margin: 1.2em; }}</style>
</head>
<body>
{body_html}
</body>
</html>"#
    );
    zip.start_file("OEBPS/chapter1.xhtml", deflated)?;
    zip.write_all(chapter.as_bytes())?;

    zip.finish()?;
    Ok(())
}

fn extract_html_body(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(start_tag) = lower.find("<body") {
        if let Some(gt_rel) = lower[start_tag..].find('>') {
            let body_start = start_tag + gt_rel + 1;
            let body_end = lower[body_start..]
                .find("</body>")
                .map(|rel| body_start + rel)
                .unwrap_or(html.len());
            return html[body_start..body_end].to_string();
        }
    }
    html.to_string()
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
