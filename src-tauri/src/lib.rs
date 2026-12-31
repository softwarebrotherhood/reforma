pub mod agent_skill;
pub mod cli;
pub mod engines;
pub mod os_menu;
pub mod portable;
pub mod types;

#[cfg(test)]
mod tests;

use cli::CliArgs;
use engines::external_engines;
use engines::registry::ConversionRegistry;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tauri_plugin_notification::NotificationExt;
use types::{
    AgentSkillTarget, BatchConversionSummary, ConversionOptions, ConversionRequest, EngineStatus,
    FileInspection, FilePreview, OsMenuStatus, PortableStatus, QuickPickPayload,
};

#[derive(Default)]
struct PendingBatchBuffer {
    generation: u64,
    files: Vec<String>,
    to_format: Option<String>,
    quick_pick: bool,
    merge: bool,
    output_dir: Option<String>,
}

pub struct AppState {
    registry: Mutex<ConversionRegistry>,
    pending_studio_files: Mutex<Vec<String>>,
    pending_hud_files: Mutex<Vec<String>>,
    cli_debouncer: Arc<Mutex<PendingBatchBuffer>>,
    cancel_flag: Arc<AtomicBool>,
}

impl AppState {
    fn new() -> Self {
        Self {
            registry: Mutex::new(ConversionRegistry::detect()),
            pending_studio_files: Mutex::new(Vec::new()),
            pending_hud_files: Mutex::new(Vec::new()),
            cli_debouncer: Arc::new(Mutex::new(PendingBatchBuffer::default())),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }
}

#[tauri::command]
fn inspect_files(state: State<AppState>, paths: Vec<String>) -> Result<Vec<FileInspection>, String> {
    let reg = state.registry.lock().map_err(|e| e.to_string())?;
    let mut results = Vec::new();
    for p in paths {
        if let Ok(info) = reg.inspect_file(&p) {
            results.push(info);
        }
    }
    Ok(results)
}

#[tauri::command]
async fn convert_files(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ConversionRequest,
) -> Result<BatchConversionSummary, String> {
    state.cancel_flag.store(false, Ordering::SeqCst);
    let cancel_flag = state.cancel_flag.clone();
    let externals = state
        .registry
        .lock()
        .map_err(|e| e.to_string())?
        .externals
        .clone();

    // Run CPU/IO-bound Rayon batch off the async IPC thread so `cancel_conversion` can be invoked concurrently!
    let summary = tauri::async_runtime::spawn_blocking(move || {
        let reg = ConversionRegistry { externals };
        reg.convert_batch_cancellable(
            &request.files,
            &request.target_format,
            &request.options,
            &cancel_flag,
        )
    })
    .await
    .map_err(|e| e.to_string())?;

    let _ = app.emit("conversion-completed", &summary);
    Ok(summary)
}

#[tauri::command]
fn cancel_conversion(state: State<AppState>) -> Result<(), String> {
    state.cancel_flag.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
fn read_file_preview(path: String) -> Result<FilePreview, String> {
    ConversionRegistry::build_file_preview(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_engine_statuses(state: State<AppState>) -> Result<Vec<EngineStatus>, String> {
    let reg = state.registry.lock().map_err(|e| e.to_string())?;
    Ok(external_engines::build_engine_statuses(&reg.externals))
}

#[tauri::command]
fn rescan_engines(state: State<AppState>) -> Result<Vec<EngineStatus>, String> {
    let mut reg = state.registry.lock().map_err(|e| e.to_string())?;
    *reg = ConversionRegistry::detect();
    Ok(external_engines::build_engine_statuses(&reg.externals))
}

#[tauri::command]
fn get_os_menu_status() -> Result<OsMenuStatus, String> {
    os_menu::get_status().map_err(|e| e.to_string())
}

#[tauri::command]
fn install_os_menu() -> Result<OsMenuStatus, String> {
    os_menu::install().map_err(|e| e.to_string())
}

#[tauri::command]
fn uninstall_os_menu() -> Result<OsMenuStatus, String> {
    os_menu::uninstall().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_portable_status() -> PortableStatus {
    portable::get_portable_status()
}

#[tauri::command]
fn detect_agent_skills() -> Vec<AgentSkillTarget> {
    agent_skill::detect_agent_targets()
}

#[tauri::command]
fn install_agent_skill(target_id: String) -> Result<Vec<AgentSkillTarget>, String> {
    let exe = os_menu::current_exe_path().map_err(|e| e.to_string())?;
    agent_skill::install_skill_for_target(&target_id, &exe).map_err(|e| e.to_string())
}

#[tauri::command]
fn uninstall_agent_skill(target_id: String) -> Result<Vec<AgentSkillTarget>, String> {
    agent_skill::uninstall_skill_for_target(&target_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn consume_pending_files(state: State<AppState>, window_label: String) -> Result<Vec<String>, String> {
    let mutex = if window_label == "quick-hud" {
        &state.pending_hud_files
    } else {
        &state.pending_studio_files
    };
    let mut guard = mutex.lock().map_err(|e| e.to_string())?;
    let out = guard.drain(..).collect();
    Ok(out)
}

#[tauri::command]
fn open_studio_with_files(
    app: AppHandle,
    state: State<AppState>,
    files: Vec<String>,
) -> Result<(), String> {
    if !files.is_empty() {
        if let Ok(mut pending) = state.pending_studio_files.lock() {
            pending.extend(files.clone());
        }
        let _ = app.emit("studio-add-files", &files);
    }
    if let Some(hud) = app.get_webview_window("quick-hud") {
        let _ = hud.hide();
    }
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.unminimize();
        let _ = main_win.set_focus();
    }
    Ok(())
}

#[tauri::command]
fn hide_quick_hud(app: AppHandle) -> Result<(), String> {
    if let Some(hud) = app.get_webview_window("quick-hud") {
        let _ = hud.hide();
    }
    Ok(())
}

#[tauri::command]
fn reveal_in_folder(path: String) -> Result<(), String> {
    let target = PathBuf::from(&path);
    let folder = if target.is_dir() {
        target.clone()
    } else {
        target
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."))
    };

    #[cfg(target_os = "windows")]
    {
        if target.is_file() {
            let _ = std::process::Command::new("explorer")
                .args(["/select,", &path])
                .spawn();
        } else {
            let _ = std::process::Command::new("explorer").arg(&folder).spawn();
        }
    }
    #[cfg(target_os = "macos")]
    {
        if target.is_file() {
            let _ = std::process::Command::new("open")
                .args(["-R", &path])
                .spawn();
        } else {
            let _ = std::process::Command::new("open").arg(&folder).spawn();
        }
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(&folder).spawn();
    }

    Ok(())
}

#[tauri::command]
fn get_platform_info() -> serde_json::Value {
    serde_json::json!({
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "version": env!("CARGO_PKG_VERSION"),
        "shortcut": if cfg!(target_os = "macos") { "Cmd+Option+R" } else { "Ctrl+Alt+R" }
    })
}

#[tauri::command]
fn set_window_theme(app: AppHandle, theme: String) -> Result<(), String> {
    let target = match theme.as_str() {
        "dark" => Some(tauri::Theme::Dark),
        "light" => Some(tauri::Theme::Light),
        _ => None,
    };
    for label in ["main", "quick-hud"] {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.set_theme(target);
        }
    }
    Ok(())
}

fn toggle_quick_hud(app: &AppHandle) {
    if let Some(hud) = app.get_webview_window("quick-hud") {
        let visible = hud.is_visible().unwrap_or(false);
        if visible {
            let _ = hud.hide();
        } else {
            let _ = hud.center();
            let _ = hud.show();
            let _ = hud.set_focus();
        }
    }
}

fn show_studio(app: &AppHandle) {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.unminimize();
        let _ = main_win.set_focus();
    }
}

/// Debounces multiple OS Explorer right-click invocations (180ms window) into a single batch action.
fn enqueue_cli_invocation(app: &AppHandle, args: CliArgs) {
    let incoming_files = args.collect_all_files();
    let is_quick_pick = args.is_quick_pick();
    if incoming_files.is_empty() && args.to_format.is_none() && !is_quick_pick {
        show_studio(app);
        return;
    }

    let state = app.state::<AppState>();
    let debouncer = state.cli_debouncer.clone();
    let gen_id: u64 = {
        let mut buf = debouncer.lock().unwrap();
        buf.generation += 1;
        for f in incoming_files {
            if !buf.files.contains(&f) {
                buf.files.push(f);
            }
        }
        if args.to_format.is_some() {
            buf.to_format = args.to_format;
        }
        if is_quick_pick {
            buf.quick_pick = true;
        }
        if args.merge {
            buf.merge = true;
        }
        if args.output_dir.is_some() {
            buf.output_dir = args.output_dir;
        }
        buf.generation
    };

    let app_clone = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(180));
        let batch = {
            let mut buf = debouncer.lock().unwrap();
            if buf.generation != gen_id {
                return;
            }
            std::mem::take(&mut *buf)
        };
        dispatch_cli_batch(&app_clone, batch);
    });
}

fn dispatch_cli_batch(app: &AppHandle, batch: PendingBatchBuffer) {
    if let Some(target_fmt) = batch.to_format {
        let reg = ConversionRegistry::detect();
        let options = ConversionOptions {
            merge_output: batch.merge,
            output_dir: batch.output_dir,
            ..Default::default()
        };
        let summary = reg.convert_batch(&batch.files, &target_fmt, &options);
        let body = if summary.failed == 0 {
            format!(
                "Converted {} file{} to {} in {} ms.",
                summary.succeeded,
                if summary.succeeded == 1 { "" } else { "s" },
                target_fmt.to_uppercase(),
                summary.total_duration_ms
            )
        } else {
            format!(
                "Converted {}/{} files to {} ({} failed).",
                summary.succeeded,
                summary.total,
                target_fmt.to_uppercase(),
                summary.failed
            )
        };
        let _ = app
            .notification()
            .builder()
            .title("Reforma — Conversion Ready")
            .body(&body)
            .show();
        let _ = app.emit("conversion-completed", &summary);
        return;
    }

    if batch.quick_pick {
        let state = app.state::<AppState>();
        if let Ok(mut pending) = state.pending_hud_files.lock() {
            pending.extend(batch.files.clone());
        }
        let _ = app.emit(
            "quick-hud-files",
            QuickPickPayload {
                files: batch.files,
                mode: "quick".into(),
            },
        );
        if let Some(hud) = app.get_webview_window("quick-hud") {
            let _ = hud.center();
            let _ = hud.show();
            let _ = hud.set_focus();
        }
        return;
    }

    if !batch.files.is_empty() {
        let state = app.state::<AppState>();
        if let Ok(mut pending) = state.pending_studio_files.lock() {
            pending.extend(batch.files.clone());
        }
        let _ = app.emit("studio-add-files", &batch.files);
        show_studio(app);
    }
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let open_studio = MenuItem::with_id(app, "open_studio", "Open Reforma", true, None::<&str>)?;
    let quick_hud = MenuItem::with_id(
        app,
        "quick_hud",
        if cfg!(target_os = "macos") {
            "Quick Reforma (Cmd+Option+R)"
        } else {
            "Quick Reforma (Ctrl+Alt+R)"
        },
        true,
        None::<&str>,
    )?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Reforma", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&open_studio, &quick_hud, &sep, &quit])?;

    let mut builder = TrayIconBuilder::with_id("reforma-tray")
        .menu(&menu)
        .tooltip("Reforma — 100% Local File Converter")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open_studio" => show_studio(app),
            "quick_hud" => toggle_quick_hud(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_quick_hud(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let startup_args: Vec<String> = std::env::args().collect();

    // Pure headless CLI fast-path (`reforma capabilities --json`, `reforma targets ...`, `reforma convert ...`)
    if let Some(exit_code) = cli::try_run_headless_cli(&startup_args) {
        std::process::exit(exit_code);
    }

    let parsed_startup = CliArgs::parse_from_slice(&startup_args);

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let cli = CliArgs::parse_from_slice(&argv);
            enqueue_cli_invocation(app, cli);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            inspect_files,
            convert_files,
            cancel_conversion,
            read_file_preview,
            get_engine_statuses,
            rescan_engines,
            get_os_menu_status,
            install_os_menu,
            uninstall_os_menu,
            get_portable_status,
            detect_agent_skills,
            install_agent_skill,
            uninstall_agent_skill,
            consume_pending_files,
            open_studio_with_files,
            hide_quick_hud,
            reveal_in_folder,
            get_platform_info,
            set_window_theme,
        ]);

    builder = builder.setup(move |app| {
        setup_tray(app)?;

        // Register global shortcut Ctrl+Alt+R (or Cmd+Option+R on macOS) — zero browser reload conflict
        let mods = if cfg!(target_os = "macos") {
            Modifiers::SUPER | Modifiers::ALT
        } else {
            Modifiers::CONTROL | Modifiers::ALT
        };
        let shortcut = Shortcut::new(Some(mods), Code::KeyR);
        let handle = app.handle().clone();
        let _ = app
            .global_shortcut()
            .on_shortcut(shortcut, move |_app, _sc, event| {
                if event.state() == ShortcutState::Pressed {
                    toggle_quick_hud(&handle);
                }
            });

        let has_files = !parsed_startup.collect_all_files().is_empty();
        if parsed_startup.start_in_tray
            || parsed_startup.to_format.is_some()
            || parsed_startup.is_quick_pick()
        {
            if let Some(main_win) = app.get_webview_window("main") {
                let _ = main_win.hide();
            }
        }
        if has_files || parsed_startup.to_format.is_some() || parsed_startup.is_quick_pick() {
            enqueue_cli_invocation(app.handle(), parsed_startup.clone());
        }

        Ok(())
    });

    builder
        .run(tauri::generate_context!())
        .expect("error while running Reforma");
}
