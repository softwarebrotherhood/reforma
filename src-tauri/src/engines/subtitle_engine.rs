use crate::types::normalize_ext;
use anyhow::{anyhow, Context, Result};
use std::fs;
use std::path::Path;

pub const SUBTITLE_INPUTS: &[&str] = &["srt", "vtt", "ass"];
pub const SUBTITLE_OUTPUTS: &[&str] = &["srt", "vtt", "ass", "txt"];

#[derive(Debug, Clone)]
pub struct SubtitleCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

pub fn can_convert_subtitle(src_ext: &str, dst_ext: &str) -> bool {
    let s = normalize_ext(src_ext);
    let d = normalize_ext(dst_ext);
    s != d && SUBTITLE_INPUTS.contains(&s.as_str()) && SUBTITLE_OUTPUTS.contains(&d.as_str())
}

pub fn convert_subtitle(
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
) -> Result<Vec<String>> {
    let src = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let dst = normalize_ext(target_ext);

    let raw = fs::read_to_string(input_path)
        .with_context(|| format!("Failed to read subtitle file {:?}", input_path))?;
    let clean = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");

    let mut warnings = Vec::new();
    let cues = match src.as_str() {
        "srt" => parse_srt(&clean),
        "vtt" => parse_vtt(&clean),
        "ass" => {
            if dst != "ass" {
                warnings.push(
                    "ASS styling tags and screen positioning were flattened to plain subtitle text."
                        .to_string(),
                );
            }
            parse_ass(&clean)
        }
        other => return Err(anyhow!("Unsupported subtitle input format: .{}", other)),
    };

    if cues.is_empty() {
        return Err(anyhow!("No subtitle cues found in {:?}", input_path));
    }

    let rendered = match dst.as_str() {
        "srt" => write_srt(&cues),
        "vtt" => write_vtt(&cues),
        "ass" => write_ass(&cues),
        "txt" => write_txt(&cues),
        other => return Err(anyhow!("Unsupported subtitle target format: .{}", other)),
    };

    fs::write(output_path, rendered)?;
    Ok(warnings)
}

fn parse_srt(input: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    for block in input.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let time_idx = lines.iter().position(|l| l.contains("-->"));
        if let Some(ti) = time_idx {
            if let Some((start_ms, end_ms)) = parse_arrow_range(lines[ti]) {
                let text = lines[ti + 1..].join("\n");
                if !text.trim().is_empty() {
                    cues.push(SubtitleCue {
                        start_ms,
                        end_ms,
                        text: strip_basic_html_tags(&text),
                    });
                }
            }
        }
    }
    cues
}

fn parse_vtt(input: &str) -> Vec<SubtitleCue> {
    let body = input
        .strip_prefix("WEBVTT")
        .unwrap_or(input)
        .trim_start();
    parse_srt(body)
}

fn parse_ass(input: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    for line in input.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("Dialogue:") else {
            continue;
        };
        // Standard ASS Dialogue format has 9 commas before the Text field:
        // Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text
        let parts: Vec<&str> = rest.splitn(10, ',').collect();
        if parts.len() < 10 {
            continue;
        }
        if let (Some(start_ms), Some(end_ms)) = (
            parse_ass_timestamp(parts[1].trim()),
            parse_ass_timestamp(parts[2].trim()),
        ) {
            let text = strip_ass_overrides(parts[9])
                .replace("\\N", "\n")
                .replace("\\n", "\n")
                .replace("\\h", " ");
            let trimmed_text = text.trim();
            if !trimmed_text.is_empty() {
                cues.push(SubtitleCue {
                    start_ms,
                    end_ms,
                    text: trimmed_text.to_string(),
                });
            }
        }
    }
    cues
}

fn parse_arrow_range(line: &str) -> Option<(u64, u64)> {
    let (left, right_raw) = line.split_once("-->")?;
    let right = right_raw.trim().split_whitespace().next()?;
    let start = parse_srt_vtt_timestamp(left.trim())?;
    let end = parse_srt_vtt_timestamp(right)?;
    Some((start, end))
}

fn parse_srt_vtt_timestamp(raw: &str) -> Option<u64> {
    let normalized = raw.replace(',', ".");
    let (hms, ms_str) = match normalized.split_once('.') {
        Some((a, b)) => (a, b),
        None => (normalized.as_str(), "0"),
    };
    let parts: Vec<&str> = hms.split(':').collect();
    let (h, m, s): (u64, u64, u64) = match parts.len() {
        3 => (parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?),
        2 => (0, parts[0].parse().ok()?, parts[1].parse().ok()?),
        _ => return None,
    };
    let ms: u64 = match ms_str.len() {
        0 => 0,
        1 => ms_str.parse::<u64>().ok()? * 100,
        2 => ms_str.parse::<u64>().ok()? * 10,
        _ => ms_str[..3].parse::<u64>().ok()?,
    };
    Some(((h * 3600) + (m * 60) + s) * 1000 + ms)
}

fn parse_ass_timestamp(raw: &str) -> Option<u64> {
    // H:MM:SS.cc (centiseconds)
    let (hms, cs_str) = raw.split_once('.').unwrap_or((raw, "0"));
    let parts: Vec<&str> = hms.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let h: u64 = parts[0].parse().ok()?;
    let m: u64 = parts[1].parse().ok()?;
    let s: u64 = parts[2].parse().ok()?;
    let cs: u64 = cs_str.get(..2).unwrap_or(cs_str).parse().ok().unwrap_or(0);
    Some(((h * 3600) + (m * 60) + s) * 1000 + cs * 10)
}

fn format_hms_ms(ms: u64, sep: char) -> String {
    let total_sec = ms / 1000;
    let rem_ms = ms % 1000;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    format!("{:02}:{:02}:{:02}{}{:03}", h, m, s, sep, rem_ms)
}

fn format_ass_time(ms: u64) -> String {
    let total_sec = ms / 1000;
    let cs = (ms % 1000) / 10;
    let h = total_sec / 3600;
    let m = (total_sec % 3600) / 60;
    let s = total_sec % 60;
    format!("{}:{:02}:{:02}.{:02}", h, m, s, cs)
}

fn write_srt(cues: &[SubtitleCue]) -> String {
    let mut out = String::new();
    for (idx, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            idx + 1,
            format_hms_ms(cue.start_ms, ','),
            format_hms_ms(cue.end_ms, ','),
            cue.text
        ));
    }
    out
}

fn write_vtt(cues: &[SubtitleCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for cue in cues {
        out.push_str(&format!(
            "{} --> {}\n{}\n\n",
            format_hms_ms(cue.start_ms, '.'),
            format_hms_ms(cue.end_ms, '.'),
            cue.text
        ));
    }
    out
}

fn write_ass(cues: &[SubtitleCue]) -> String {
    let mut out = String::from(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: 1920\nPlayResY: 1080\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,48,&H00FFFFFF,&H000000FF,&H00000000,&H64000000,0,0,0,0,100,100,0,0,1,2,1,2,20,20,24,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
    );
    for cue in cues {
        let escaped = cue.text.replace('\n', "\\N");
        out.push_str(&format!(
            "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
            format_ass_time(cue.start_ms),
            format_ass_time(cue.end_ms),
            escaped
        ));
    }
    out
}

fn write_txt(cues: &[SubtitleCue]) -> String {
    cues.iter()
        .map(|c| c.text.trim())
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn strip_ass_overrides(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut depth = 0usize;
    for ch in input.chars() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn strip_basic_html_tags(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}
