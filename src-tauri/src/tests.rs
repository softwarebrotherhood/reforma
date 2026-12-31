use crate::agent_skill;
use crate::cli::CliArgs;
use crate::engines::registry::ConversionRegistry;
use crate::engines::{data_engine, document_engine, image_engine, pdf_engine};
use crate::os_menu;
use crate::portable;
use crate::types::ConversionOptions;
use image::{DynamicImage, Rgba, RgbaImage};
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn create_sample_png(dir: &Path, name: &str, w: u32, h: u32) -> std::path::PathBuf {
    let mut img = RgbaImage::new(w, h);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgba([
            ((x * 5 + y) % 255) as u8,
            ((y * 7 + x) % 255) as u8,
            ((x ^ y) % 255) as u8,
            if x < w / 2 { 255 } else { 200 },
        ]);
    }
    let path = dir.join(name);
    DynamicImage::ImageRgba8(img).save(&path).unwrap();
    path
}

#[test]
fn test_raster_image_conversions_resize_and_target_size_shrink() {
    let tmp = TempDir::new().unwrap();
    let src = create_sample_png(tmp.path(), "sample.png", 320, 200);
    let reg = ConversionRegistry::detect();

    for fmt in &["webp", "jpg", "bmp", "gif", "ico", "tiff"] {
        let opts = ConversionOptions {
            quality: 82,
            max_width: Some(64),
            ..Default::default()
        };
        let res = reg.convert_single(&src, fmt, &opts);
        assert!(res.success, "Failed converting PNG -> {}: {:?}", fmt, res.error);
        assert_eq!(res.output_paths.len(), 1);
        assert!(Path::new(&res.output_paths[0]).is_file());
        assert!(res.output_bytes > 0);
    }

    // Target-size shrink under 8 KB
    let shrink_dir = tmp.path().join("shrink");
    fs::create_dir_all(&shrink_dir).unwrap();
    let shrink_res = reg.convert_single(
        &src,
        "jpg",
        &ConversionOptions {
            target_size_kb: Some(8),
            output_dir: Some(shrink_dir.display().to_string()),
            ..Default::default()
        },
    );
    assert!(shrink_res.success);
    assert!(shrink_res.output_bytes <= 8 * 1024);
}

#[test]
fn test_svg_to_png_ico_and_pdf() {
    let tmp = TempDir::new().unwrap();
    let svg_path = tmp.path().join("icon.svg");
    fs::write(
        &svg_path,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">
            <rect x="4" y="4" width="56" height="56" rx="12" fill="#0078D4"/>
            <circle cx="32" cy="32" r="16" fill="#ffffff"/>
        </svg>"##,
    )
    .unwrap();

    let reg = ConversionRegistry::detect();
    let opts = ConversionOptions {
        svg_scale: 200,
        ..Default::default()
    };

    let png_res = reg.convert_single(&svg_path, "png", &opts);
    assert!(png_res.success, "SVG -> PNG failed: {:?}", png_res.error);
    let img = image::open(&png_res.output_paths[0]).unwrap();
    assert_eq!(img.width(), 128);
    assert_eq!(img.height(), 128);

    let ico_res = reg.convert_single(&svg_path, "ico", &opts);
    assert!(ico_res.success, "SVG -> ICO failed: {:?}", ico_res.error);

    let pdf_res = reg.convert_single(&svg_path, "pdf", &opts);
    assert!(pdf_res.success, "SVG -> PDF failed: {:?}", pdf_res.error);
    assert!(Path::new(&pdf_res.output_paths[0]).is_file());
}

#[test]
fn test_pdf_images_merge_split_text_preview_and_pure_rust_rasterize() {
    let tmp = TempDir::new().unwrap();
    let img1 = create_sample_png(tmp.path(), "page1.png", 100, 120);
    let img2 = create_sample_png(tmp.path(), "page2.png", 120, 80);

    let reg = ConversionRegistry::detect();
    let merge_opts = ConversionOptions {
        merge_output: true,
        ..Default::default()
    };
    let batch = reg.convert_batch(
        &[img1.display().to_string(), img2.display().to_string()],
        "pdf",
        &merge_opts,
    );
    assert_eq!(batch.succeeded, 1);
    let combined_pdf = Path::new(&batch.results[0].output_paths[0]);
    let loaded = lopdf::Document::load(combined_pdf).unwrap();
    assert_eq!(loaded.get_pages().len(), 2);

    // Split PDF
    let split_dir = tmp.path().join("split");
    fs::create_dir_all(&split_dir).unwrap();
    let split_res = reg.convert_single(
        combined_pdf,
        "pdf",
        &ConversionOptions {
            output_dir: Some(split_dir.display().to_string()),
            ..Default::default()
        },
    );
    assert!(split_res.success, "PDF split failed: {:?}", split_res.error);
    assert_eq!(split_res.output_paths.len(), 2);

    // Re-merge split PDFs
    let merged_dir = tmp.path().join("merged");
    fs::create_dir_all(&merged_dir).unwrap();
    let remerge = reg.convert_batch(
        &split_res.output_paths,
        "pdf",
        &ConversionOptions {
            merge_output: true,
            output_dir: Some(merged_dir.display().to_string()),
            ..Default::default()
        },
    );
    assert_eq!(remerge.succeeded, 1);

    // Markdown -> PDF -> TXT + Hayro PNG + Preview
    let md_path = tmp.path().join("notes.md");
    fs::write(
        &md_path,
        "# Reforma by SoftwareBrotherHood\n\nReforma converts files **100% locally**.",
    )
    .unwrap();
    let md_pdf_res = reg.convert_single(&md_path, "pdf", &ConversionOptions::default());
    assert!(md_pdf_res.success);
    let md_pdf = Path::new(&md_pdf_res.output_paths[0]);

    let txt_res = reg.convert_single(md_pdf, "txt", &ConversionOptions::default());
    assert!(txt_res.success);
    assert!(fs::read_to_string(&txt_res.output_paths[0])
        .unwrap()
        .contains("SoftwareBrotherHood"));

    let preview = ConversionRegistry::build_file_preview(&md_pdf.display().to_string()).unwrap();
    assert_eq!(preview.kind, "pdf");
    assert!(preview.data_url.as_deref().unwrap_or("").starts_with("data:image/png;base64,"));

    let png_out_dir = tmp.path().join("pdf_pages");
    fs::create_dir_all(&png_out_dir).unwrap();
    let raster_res = reg.convert_single(
        md_pdf,
        "png",
        &ConversionOptions {
            pdf_dpi: 120,
            output_dir: Some(png_out_dir.display().to_string()),
            ..Default::default()
        },
    );
    assert!(raster_res.success);
    assert_eq!(raster_res.output_paths.len(), 1);
}

#[test]
fn test_subtitles_epub_and_archive_tier1_engines() {
    let tmp = TempDir::new().unwrap();
    let reg = ConversionRegistry::detect();

    // 1. Subtitles: SRT -> VTT -> ASS -> TXT
    let srt_path = tmp.path().join("clip.srt");
    fs::write(
        &srt_path,
        "1\n00:00:01,500 --> 00:00:04,250\nWelcome to Reforma.\n\n2\n00:00:05,000 --> 00:00:08,000\n100% offline conversion.\n",
    )
    .unwrap();
    let vtt_res = reg.convert_single(&srt_path, "vtt", &ConversionOptions::default());
    assert!(vtt_res.success, "SRT -> VTT failed: {:?}", vtt_res.error);
    let vtt_str = fs::read_to_string(&vtt_res.output_paths[0]).unwrap();
    assert!(vtt_str.starts_with("WEBVTT"));
    assert!(vtt_str.contains("00:00:01.500 --> 00:00:04.250"));

    let ass_res = reg.convert_single(Path::new(&vtt_res.output_paths[0]), "ass", &ConversionOptions::default());
    assert!(ass_res.success);
    assert!(fs::read_to_string(&ass_res.output_paths[0]).unwrap().contains("Dialogue:"));

    let txt_res = reg.convert_single(Path::new(&ass_res.output_paths[0]), "txt", &ConversionOptions::default());
    assert!(txt_res.success);
    assert!(!txt_res.warnings.is_empty()); // Should warn about ASS styling flattened!
    assert!(fs::read_to_string(&txt_res.output_paths[0]).unwrap().contains("Welcome to Reforma."));

    // 2. E-Books: MD -> EPUB -> TXT & PDF
    let book_md = tmp.path().join("handbook.md");
    fs::write(&book_md, "# Reforma Handbook\n\nChapter one introduces fast offline workflows.").unwrap();
    let epub_res = reg.convert_single(&book_md, "epub", &ConversionOptions::default());
    assert!(epub_res.success, "MD -> EPUB failed: {:?}", epub_res.error);
    let epub_path = Path::new(&epub_res.output_paths[0]);

    let epub_txt = reg.convert_single(epub_path, "txt", &ConversionOptions::default());
    assert!(epub_txt.success, "EPUB -> TXT failed: {:?}", epub_txt.error);
    assert!(fs::read_to_string(&epub_txt.output_paths[0]).unwrap().contains("Chapter one"));

    let epub_pdf = reg.convert_single(epub_path, "pdf", &ConversionOptions::default());
    assert!(epub_pdf.success, "EPUB -> PDF failed: {:?}", epub_pdf.error);

    // 3. Archives: Pack 2 PNGs -> ZIP -> Extract & ZIP -> PDF
    let p1 = create_sample_png(tmp.path(), "a.png", 80, 60);
    let p2 = create_sample_png(tmp.path(), "b.png", 80, 60);
    let zip_batch = reg.convert_batch(
        &[p1.display().to_string(), p2.display().to_string()],
        "zip",
        &ConversionOptions::default(),
    );
    assert_eq!(zip_batch.succeeded, 1);
    let zip_path = Path::new(&zip_batch.results[0].output_paths[0]);
    assert!(zip_path.is_file());

    let ext_res = reg.convert_single(zip_path, "extract", &ConversionOptions::default());
    assert!(ext_res.success, "ZIP extract failed: {:?}", ext_res.error);
    assert!(Path::new(&ext_res.output_paths[0]).join("a.png").is_file());

    let zip_pdf = reg.convert_single(zip_path, "pdf", &ConversionOptions::default());
    assert!(zip_pdf.success, "ZIP images -> PDF failed: {:?}", zip_pdf.error);
    assert_eq!(lopdf::Document::load(&zip_pdf.output_paths[0]).unwrap().get_pages().len(), 2);
}

#[test]
fn test_document_and_data_tier1_roundtrips() {
    let tmp = TempDir::new().unwrap();
    let md_path = tmp.path().join("readme.md");
    fs::write(&md_path, "# Welcome to Reforma\n\nZero telemetry.").unwrap();

    let html_out = tmp.path().join("readme.html");
    document_engine::convert_document_tier1(&md_path, &html_out, "html").unwrap();
    assert!(fs::read_to_string(&html_out).unwrap().contains("<h1>Welcome to Reforma</h1>"));

    let docx_out = tmp.path().join("readme.docx");
    document_engine::convert_document_tier1(&md_path, &docx_out, "docx").unwrap();
    let txt_out = tmp.path().join("from_docx.txt");
    document_engine::convert_document_tier1(&docx_out, &txt_out, "txt").unwrap();
    assert!(fs::read_to_string(&txt_out).unwrap().contains("Zero telemetry."));

    let csv_path = tmp.path().join("users.csv");
    fs::write(&csv_path, "name,role,stars\nAlice,Maintainer,420\n").unwrap();
    let opts = ConversionOptions::default();
    let xlsx_path = tmp.path().join("users.xlsx");
    data_engine::convert_data(&csv_path, &xlsx_path, "xlsx", &opts).unwrap();
    let csv_back = tmp.path().join("users_back.csv");
    data_engine::convert_data(&xlsx_path, &csv_back, "csv", &opts).unwrap();
    assert!(fs::read_to_string(&csv_back).unwrap().contains("Alice,Maintainer,420"));
}

#[test]
fn test_os_menus_portable_agent_skill_and_cli() {
    let fake_exe = Path::new("/usr/local/bin/reforma");

    let win_cmd = os_menu::windows::build_command_string(
        Path::new(r"C:\Program Files\Reforma\reforma.exe"),
        "--to webp --files \"%1\"",
    );
    assert!(win_cmd.contains("reforma.exe"));
    assert!(os_menu::windows::all_registered_extensions().contains(&".srt"));
    assert!(os_menu::windows::all_registered_extensions().contains(&".epub"));
    assert!(os_menu::windows::all_registered_extensions().contains(&".zip"));

    assert!(os_menu::macos::generate_info_plist("Convert with Reforma...").contains("Reforma"));
    assert!(os_menu::linux::generate_dolphin_desktop(fake_exe).contains("X-KDE-Submenu=Reforma"));
    assert!(os_menu::linux::generate_thunar_uca_entry(fake_exe).contains("reforma-quick-convert"));

    // Portable detection
    let tmp = TempDir::new().unwrap();
    let fake_bin = tmp.path().join("reforma.exe");
    assert!(!portable::detect_portable_status_for_exe(&fake_bin).is_portable);
    fs::write(tmp.path().join(portable::PORTABLE_MARKER_NAME), "").unwrap();
    assert!(portable::detect_portable_status_for_exe(&fake_bin).is_portable);

    // Agent skill markdown
    let skill_md = agent_skill::generate_skill_markdown(fake_exe);
    assert!(skill_md.contains("name: reforma"));
    assert!(skill_md.contains("capabilities --json"));

    // CLI parsing
    let cli = CliArgs::parse_from_slice(&[
        "reforma".into(),
        "--to".into(),
        "webp".into(),
        "--files".into(),
        "a.png".into(),
    ]);
    assert_eq!(cli.to_format.as_deref(), Some("webp"));
    assert_eq!(cli.collect_all_files(), vec!["a.png"]);
}

#[test]
fn test_page_range_and_thumbnail() {
    let pages = pdf_engine::parse_page_range("1-3, 5", 8).unwrap();
    assert_eq!(pages.into_iter().collect::<Vec<_>>(), vec![1, 2, 3, 5]);
    let tmp = TempDir::new().unwrap();
    let img = create_sample_png(tmp.path(), "thumb.png", 120, 90);
    assert!(image_engine::generate_thumbnail_data_url(&img)
        .unwrap()
        .starts_with("data:image/png;base64,"));
}
