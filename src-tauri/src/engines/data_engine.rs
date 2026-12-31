use crate::types::{normalize_ext, ConversionOptions};
use anyhow::{anyhow, Context, Result};
use calamine::{open_workbook_auto, Data, Reader};
use rust_xlsxwriter::{Format, Workbook};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub const DATA_FORMATS: &[&str] = &["csv", "json", "yaml", "toml", "xlsx"];
pub const DATA_INPUT_EXTS: &[&str] = &["csv", "json", "yaml", "toml", "xlsx", "xls", "ods"];

pub fn can_convert_data(src_ext: &str, dst_ext: &str) -> bool {
    let s = normalize_ext(src_ext);
    let d = normalize_ext(dst_ext);
    DATA_INPUT_EXTS.contains(&s.as_str()) && DATA_FORMATS.contains(&d.as_str())
}

pub fn convert_data(
    input_path: &Path,
    output_path: &Path,
    target_ext: &str,
    options: &ConversionOptions,
) -> Result<()> {
    let src_ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .map(normalize_ext)
        .unwrap_or_default();
    let dst_ext = normalize_ext(target_ext);

    let value = read_to_value(input_path, &src_ext, options)?;
    write_from_value(&value, output_path, &dst_ext, options)
}

fn read_to_value(path: &Path, src_ext: &str, options: &ConversionOptions) -> Result<Value> {
    match src_ext {
        "json" => {
            let text = fs::read_to_string(path)?;
            serde_json::from_str(&text).context("Invalid JSON input")
        }
        "yaml" => {
            let text = fs::read_to_string(path)?;
            serde_yaml::from_str(&text).context("Invalid YAML input")
        }
        "toml" => {
            let text = fs::read_to_string(path)?;
            let toml_val: toml::Value = toml::from_str(&text).context("Invalid TOML input")?;
            serde_json::to_value(toml_val).context("Failed to map TOML to JSON model")
        }
        "csv" => {
            let mut rdr = csv::ReaderBuilder::new()
                .delimiter(options.csv_delimiter as u8)
                .flexible(true)
                .from_path(path)
                .context("Failed to read CSV file")?;

            let headers: Vec<String> = rdr
                .headers()
                .context("Missing CSV headers")?
                .iter()
                .map(|s| s.to_string())
                .collect();

            let mut rows = Vec::new();
            for rec in rdr.records() {
                let record = rec?;
                let mut obj = Map::new();
                for (idx, header) in headers.iter().enumerate() {
                    let raw = record.get(idx).unwrap_or("");
                    obj.insert(header.clone(), infer_scalar(raw));
                }
                rows.push(Value::Object(obj));
            }
            Ok(Value::Array(rows))
        }
        "xlsx" | "xls" | "ods" => {
            let mut wb = open_workbook_auto(path)
                .with_context(|| format!("Failed to open spreadsheet {:?}", path))?;
            let sheet_names = wb.sheet_names().to_vec();
            let first = sheet_names
                .first()
                .ok_or_else(|| anyhow!("Spreadsheet contains no worksheets"))?;
            let range = wb
                .worksheet_range(first)
                .context("Failed to read first worksheet")?;

            let mut iter = range.rows();
            let headers: Vec<String> = match iter.next() {
                Some(row) => row
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let s = cell_to_string(c);
                        if s.is_empty() {
                            format!("column_{}", i + 1)
                        } else {
                            s
                        }
                    })
                    .collect(),
                None => return Ok(Value::Array(vec![])),
            };

            let mut rows = Vec::new();
            for row in iter {
                let mut obj = Map::new();
                let mut all_empty = true;
                for (i, header) in headers.iter().enumerate() {
                    let cell = row.get(i).unwrap_or(&Data::Empty);
                    if !matches!(cell, Data::Empty) {
                        all_empty = false;
                    }
                    obj.insert(header.clone(), cell_to_json(cell));
                }
                if !all_empty {
                    rows.push(Value::Object(obj));
                }
            }
            Ok(Value::Array(rows))
        }
        other => Err(anyhow!("Unsupported structured data input format: {}", other)),
    }
}

fn write_from_value(
    value: &Value,
    output_path: &Path,
    dst_ext: &str,
    options: &ConversionOptions,
) -> Result<()> {
    match dst_ext {
        "json" => {
            let text = if options.pretty_data {
                serde_json::to_string_pretty(value)?
            } else {
                serde_json::to_string(value)?
            };
            fs::write(output_path, text)?;
        }
        "yaml" => {
            let text = serde_yaml::to_string(value)?;
            fs::write(output_path, text)?;
        }
        "toml" => {
            // TOML requires a top-level table; wrap arrays under `items` automatically
            let wrapped = match value {
                Value::Object(_) => value.clone(),
                other => {
                    let mut root = Map::new();
                    root.insert("items".to_string(), other.clone());
                    Value::Object(root)
                }
            };
            let cleaned = strip_nulls_for_toml(&wrapped);
            let text = if options.pretty_data {
                toml::to_string_pretty(&cleaned).context("Failed to serialize TOML")?
            } else {
                toml::to_string(&cleaned).context("Failed to serialize TOML")?
            };
            fs::write(output_path, text)?;
        }
        "csv" => {
            let (headers, rows) = flatten_to_table(value)?;
            let mut wtr = csv::WriterBuilder::new()
                .delimiter(options.csv_delimiter as u8)
                .from_path(output_path)?;
            wtr.write_record(&headers)?;
            for row in rows {
                wtr.write_record(&row)?;
            }
            wtr.flush()?;
        }
        "xlsx" => {
            let (headers, rows) = flatten_to_table(value)?;
            let mut workbook = Workbook::new();
            let sheet = workbook.add_worksheet();
            let header_fmt = Format::new().set_bold();

            for (col, h) in headers.iter().enumerate() {
                sheet.write_string_with_format(0, col as u16, h, &header_fmt)?;
            }
            for (r_idx, row) in rows.iter().enumerate() {
                for (c_idx, cell) in row.iter().enumerate() {
                    if let Ok(num) = cell.parse::<f64>() {
                        if num.is_finite() && !cell.starts_with('0') || cell == "0" {
                            sheet.write_number((r_idx + 1) as u32, c_idx as u16, num)?;
                            continue;
                        }
                    }
                    sheet.write_string((r_idx + 1) as u32, c_idx as u16, cell)?;
                }
            }
            sheet.autofit();
            workbook.save(output_path)?;
        }
        other => return Err(anyhow!("Unsupported structured data target format: {}", other)),
    }
    Ok(())
}

fn flatten_to_table(value: &Value) -> Result<(Vec<String>, Vec<Vec<String>>)> {
    let arr: Vec<Value> = match value {
        Value::Array(items) => items.clone(),
        Value::Object(map) => {
            // If object contains a single array field (like TOML `items`), unwrap it
            if map.len() == 1 {
                if let Some(Value::Array(items)) = map.values().next() {
                    items.clone()
                } else {
                    vec![value.clone()]
                }
            } else {
                vec![value.clone()]
            }
        }
        scalar => vec![scalar.clone()],
    };

    if arr.is_empty() {
        return Ok((vec!["value".to_string()], vec![]));
    }

    // Check if elements are JSON objects
    let has_objects = arr.iter().any(|v| v.is_object());
    if !has_objects {
        let rows = arr.iter().map(|v| vec![value_to_cell_str(v)]).collect();
        return Ok((vec!["value".to_string()], rows));
    }

    // Preserve first object's key order, then append any additional keys deterministically
    let mut headers: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for item in &arr {
        if let Value::Object(map) = item {
            for k in map.keys() {
                if seen.insert(k.clone()) {
                    headers.push(k.clone());
                }
            }
        }
    }

    let mut rows = Vec::with_capacity(arr.len());
    for item in &arr {
        let mut row = Vec::with_capacity(headers.len());
        match item {
            Value::Object(map) => {
                for h in &headers {
                    let v = map.get(h).unwrap_or(&Value::Null);
                    row.push(value_to_cell_str(v));
                }
            }
            other => {
                row.push(value_to_cell_str(other));
                while row.len() < headers.len() {
                    row.push(String::new());
                }
            }
        }
        rows.push(row);
    }

    Ok((headers, rows))
}

fn value_to_cell_str(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

fn infer_scalar(raw: &str) -> Value {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::String(String::new());
    }
    if trimmed.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if trimmed.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if let Ok(i) = trimmed.parse::<i64>() {
        if !(trimmed.starts_with('0') && trimmed.len() > 1) {
            return Value::Number(i.into());
        }
    }
    if let Ok(f) = trimmed.parse::<f64>() {
        if f.is_finite() {
            if let Some(n) = serde_json::Number::from_f64(f) {
                return Value::Number(n);
            }
        }
    }
    Value::String(raw.to_string())
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => {
            if f.fract() == 0.0 {
                format!("{:.0}", f)
            } else {
                f.to_string()
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("{:?}", e),
    }
}

fn cell_to_json(cell: &Data) -> Value {
    match cell {
        Data::Empty => Value::Null,
        Data::String(s) => Value::String(s.clone()),
        Data::Int(i) => Value::Number((*i).into()),
        Data::Float(f) => {
            if f.fract() == 0.0 && *f >= (i64::MIN as f64) && *f <= (i64::MAX as f64) {
                Value::Number((*f as i64).into())
            } else {
                serde_json::Number::from_f64(*f)
                    .map(Value::Number)
                    .unwrap_or(Value::Null)
            }
        }
        Data::Bool(b) => Value::Bool(*b),
        Data::DateTime(dt) => Value::String(dt.to_string()),
        Data::DateTimeIso(s) | Data::DurationIso(s) => Value::String(s.clone()),
        Data::Error(e) => Value::String(format!("{:?}", e)),
    }
}

fn strip_nulls_for_toml(v: &Value) -> Value {
    match v {
        Value::Null => Value::String(String::new()),
        Value::Array(arr) => Value::Array(arr.iter().map(strip_nulls_for_toml).collect()),
        Value::Object(map) => {
            let mut out = Map::new();
            for (k, val) in map {
                if !val.is_null() {
                    out.insert(k.clone(), strip_nulls_for_toml(val));
                }
            }
            Value::Object(out)
        }
        other => other.clone(),
    }
}
