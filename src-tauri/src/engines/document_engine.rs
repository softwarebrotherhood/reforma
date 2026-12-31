use crate::types::normalize_ext;
use anyhow::{anyhow, Context, Result};
use pulldown_cmark::{html, Options, Parser};
use quick_xml::events::Event;
use quick_xml::Reader as XmlReader;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

pub const DOC_TIER1_INPUTS: &[&str] = &["md", "html", "txt", "docx"];
pub const DOC_TIER1_OUTPUTS: &[&str] = &["md", "html", "txt", "docx"];

pub fn can_convert_doc_tier1(src_ext: &str, dst_ext: &str) -> bool {
    let s = normalize_ext(src_ext);
    let d = normalize_ext(dst_ext);
    if s == d {
        return false;
    }
    DOC_TIER1_INPUTS.contains(&s.as_str()) && DOC_TIER1_OUTPUTS.contains(&d.as_str())
}

pub fn convert_document_tier1(input_path: &Path, output_path: &Path, target_ext: &str) -> Result<()> {
    let src_ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let dst_ext = normalize_ext(target_ext);

    let title = input_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Document");

    match (src_ext.as_str(), dst_ext.as_str()) {
        ("md", "html") => {
            let md = fs::read_to_string(input_path)?;
            let rendered = markdown_to_styled_html(&md, title);
            fs::write(output_path, rendered)?;
        }
        ("md", "txt") => {
            let md = fs::read_to_string(input_path)?;
            let body_html = markdown_to_body_html(&md);
            let txt = html2text::from_read(body_html.as_bytes(), 100)
                .unwrap_or_else(|_| md.clone());
            fs::write(output_path, txt)?;
        }
        ("md", "docx") => {
            let md = fs::read_to_string(input_path)?;
            let paragraphs = parse_markdown_paragraphs(&md);
            write_simple_docx(output_path, &paragraphs)?;
        }
        ("html", "txt") => {
            let raw = fs::read_to_string(input_path)?;
            let txt = html2text::from_read(raw.as_bytes(), 100)
                .context("Failed to extract text from HTML")?;
            fs::write(output_path, txt)?;
        }
        ("html", "md") => {
            let raw = fs::read_to_string(input_path)?;
            let md = html2text::from_read(raw.as_bytes(), 100)
                .context("Failed to convert HTML to Markdown")?;
            fs::write(output_path, md)?;
        }
        ("html", "docx") => {
            let raw = fs::read_to_string(input_path)?;
            let txt = html2text::from_read(raw.as_bytes(), 100)
                .context("Failed to extract text from HTML")?;
            let paragraphs: Vec<(String, bool)> = txt
                .lines()
                .map(|l| (l.to_string(), false))
                .collect();
            write_simple_docx(output_path, &paragraphs)?;
        }
        ("txt", "html") => {
            let txt = fs::read_to_string(input_path)?;
            let escaped = escape_html(&txt);
            let body = escaped
                .split("\n\n")
                .map(|p| format!("<p>{}</p>", p.replace('\n', "<br/>")))
                .collect::<Vec<_>>()
                .join("\n");
            let doc = wrap_html_template(title, &body);
            fs::write(output_path, doc)?;
        }
        ("txt", "md") => {
            let txt = fs::read_to_string(input_path)?;
            fs::write(output_path, txt)?;
        }
        ("txt", "docx") => {
            let txt = fs::read_to_string(input_path)?;
            let paragraphs: Vec<(String, bool)> = txt
                .lines()
                .map(|l| (l.to_string(), false))
                .collect();
            write_simple_docx(output_path, &paragraphs)?;
        }
        ("docx", "txt") => {
            let paragraphs = read_docx_paragraphs(input_path)?;
            let text = paragraphs
                .into_iter()
                .map(|(t, _)| t)
                .collect::<Vec<_>>()
                .join("\n\n");
            fs::write(output_path, text)?;
        }
        ("docx", "md") => {
            let paragraphs = read_docx_paragraphs(input_path)?;
            let md = paragraphs
                .into_iter()
                .map(|(t, is_heading)| {
                    if is_heading {
                        format!("## {}", t)
                    } else {
                        t
                    }
                })
                .collect::<Vec<_>>()
                .join("\n\n");
            fs::write(output_path, md)?;
        }
        ("docx", "html") => {
            let paragraphs = read_docx_paragraphs(input_path)?;
            let body = paragraphs
                .into_iter()
                .map(|(t, is_heading)| {
                    let esc = escape_html(&t);
                    if is_heading {
                        format!("<h2>{}</h2>", esc)
                    } else {
                        format!("<p>{}</p>", esc)
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            fs::write(output_path, wrap_html_template(title, &body))?;
        }
        (s, d) => return Err(anyhow!("Tier 1 DocumentEngine does not convert {} -> {}", s, d)),
    }

    Ok(())
}

/// Extract clean lines from TXT, MD, HTML, or DOCX for native PDF creation.
pub fn extract_plain_lines_for_pdf(input_path: &Path) -> Result<Vec<(String, bool)>> {
    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();

    match ext.as_str() {
        "txt" => {
            let raw = fs::read_to_string(input_path)?;
            Ok(raw.lines().map(|l| (l.to_string(), false)).collect())
        }
        "md" => {
            let raw = fs::read_to_string(input_path)?;
            Ok(parse_markdown_paragraphs(&raw))
        }
        "html" => {
            let raw = fs::read_to_string(input_path)?;
            let txt = html2text::from_read(raw.as_bytes(), 92)?;
            Ok(txt.lines().map(|l| (l.to_string(), false)).collect())
        }
        "docx" => read_docx_paragraphs(input_path),
        other => Err(anyhow!("Cannot extract text for PDF from .{}", other)),
    }
}

pub fn markdown_to_body_html(md: &str) -> String {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    opts.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::new_ext(md, opts);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);
    html_out
}

pub fn markdown_to_styled_html(md: &str, title: &str) -> String {
    let body = markdown_to_body_html(md);
    wrap_html_template(title, &body)
}

fn wrap_html_template(title: &str, body: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>{title}</title>
  <style>
    :root {{ color-scheme: light dark; }}
    body {{
      font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Inter, Roboto, sans-serif;
      max-width: 780px;
      margin: 2.5rem auto;
      padding: 0 1.5rem;
      line-height: 1.65;
      color: #1e293b;
      background: #ffffff;
    }}
    @media (prefers-color-scheme: dark) {{
      body {{ color: #e2e8f0; background: #0f172a; }}
      code, pre {{ background: #1e293b; }}
      th, td {{ border-color: #334155; }}
    }}
    h1, h2, h3 {{ line-height: 1.25; margin-top: 1.8rem; }}
    pre {{ padding: 1rem; border-radius: 8px; overflow-x: auto; background: #f1f5f9; }}
    code {{ padding: 0.15rem 0.35rem; border-radius: 4px; background: #f1f5f9; font-size: 0.9em; }}
    table {{ border-collapse: collapse; width: 100%; margin: 1.2rem 0; }}
    th, td {{ border: 1px solid #cbd5e1; padding: 0.5rem 0.75rem; text-align: left; }}
    blockquote {{ border-left: 3px solid #10b981; margin: 1rem 0; padding-left: 1rem; opacity: 0.9; }}
  </style>
</head>
<body>
{body}
</body>
</html>
"#,
        title = escape_html(title),
        body = body
    )
}

fn parse_markdown_paragraphs(md: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    for line in md.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('#') {
            let heading = rest.trim_start_matches('#').trim();
            if !heading.is_empty() {
                out.push((heading.to_string(), true));
            }
        } else {
            let clean = trimmed
                .replace("**", "")
                .replace("__", "")
                .replace('`', "");
            out.push((clean, false));
        }
    }
    out
}

pub fn read_docx_paragraphs(path: &Path) -> Result<Vec<(String, bool)>> {
    let file = File::open(path).with_context(|| format!("Failed to open DOCX {:?}", path))?;
    let mut archive = ZipArchive::new(file).context("Invalid DOCX zip container")?;
    let mut doc_xml = archive
        .by_name("word/document.xml")
        .context("DOCX missing word/document.xml")?;
    let mut xml_str = String::new();
    doc_xml.read_to_string(&mut xml_str)?;

    let mut reader = XmlReader::from_str(&xml_str);
    reader.config_mut().trim_text(false);

    let mut paragraphs: Vec<(String, bool)> = Vec::new();
    let mut current_para = String::new();
    let mut is_heading = false;
    let mut in_text = false;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = e.name();
                let local = local_xml_name(name.as_ref());
                if local == b"p" {
                    current_para.clear();
                    is_heading = false;
                } else if local == b"t" {
                    in_text = true;
                } else if local == b"pStyle" {
                    for attr in e.attributes().flatten() {
                        if local_xml_name(attr.key.as_ref()) == b"val" {
                            if let Ok(val) = attr.unescape_value() {
                                if val.to_ascii_lowercase().contains("heading")
                                    || val.eq_ignore_ascii_case("title")
                                {
                                    is_heading = true;
                                }
                            }
                        }
                    }
                }
            }
            Ok(Event::Empty(e)) => {
                let name = e.name();
                let local = local_xml_name(name.as_ref());
                if local == b"pStyle" {
                    for attr in e.attributes().flatten() {
                        if local_xml_name(attr.key.as_ref()) == b"val" {
                            if let Ok(val) = attr.unescape_value() {
                                if val.to_ascii_lowercase().contains("heading")
                                    || val.eq_ignore_ascii_case("title")
                                {
                                    is_heading = true;
                                }
                            }
                        }
                    }
                } else if local == b"tab" {
                    current_para.push('\t');
                } else if local == b"br" {
                    current_para.push('\n');
                }
            }
            Ok(Event::Text(e)) if in_text => {
                if let Ok(t) = e.unescape() {
                    current_para.push_str(&t);
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                let local = local_xml_name(name.as_ref());
                if local == b"t" {
                    in_text = false;
                } else if local == b"p" {
                    let trimmed = current_para.trim().to_string();
                    if !trimmed.is_empty() {
                        paragraphs.push((trimmed, is_heading));
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(anyhow!("Failed to parse DOCX XML: {}", err)),
            _ => {}
        }
        buf.clear();
    }

    Ok(paragraphs)
}

pub fn write_simple_docx(output_path: &Path, paragraphs: &[(String, bool)]) -> Result<()> {
    let file = File::create(output_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    zip.start_file("[Content_Types].xml", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#,
    )?;

    zip.start_file("_rels/.rels", options)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#,
    )?;

    let mut body = String::new();
    for (text, is_heading) in paragraphs {
        let escaped = escape_xml(text);
        if *is_heading {
            body.push_str(&format!(
                "<w:p><w:r><w:rPr><w:b/><w:sz w:val=\"32\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                escaped
            ));
        } else {
            body.push_str(&format!(
                "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                escaped
            ));
        }
    }

    let doc_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {body}
    <w:sectPr/>
  </w:body>
</w:document>"#
    );

    zip.start_file("word/document.xml", options)?;
    zip.write_all(doc_xml.as_bytes())?;
    zip.finish()?;
    Ok(())
}

fn local_xml_name(raw: &[u8]) -> &[u8] {
    match raw.iter().position(|&b| b == b':') {
        Some(idx) => &raw[idx + 1..],
        None => raw,
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn escape_xml(s: &str) -> String {
    escape_html(s).replace('\'', "&apos;")
}
