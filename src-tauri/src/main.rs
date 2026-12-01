#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use std::sync::Arc;

use commands::AppState;
use snapvault_core::{JobStatus, SettingsRepository, ThemeMode};
use snapvault_engine::DownloadEngine;
use snapvault_infra::{
    AppPaths, DpapiCookieVault, HttpRangeDownloader, SidecarManager, SqliteStore, ThumbnailCache,
    init_logging,
};
use snapvault_providers::{DomainRateLimiter, ProviderContext, ProviderRegistry};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_notification::NotificationExt;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let Ok(rt) = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(4)
        .thread_stack_size(512 * 1024)
        .enable_all()
        .build()
    else {
        std::process::exit(1);
    };

    let _rt_guard = rt.enter();
    tauri::async_runtime::set(rt.handle().clone());

    let Ok(paths) = AppPaths::discover() else {
        std::process::exit(1);
    };
    let _log_guard = init_logging(&paths.logs_dir);

    let Ok(store_raw) = SqliteStore::open(&paths.database_file, &paths.default_downloads_dir)
    else {
        std::process::exit(1);
    };
    let store = Arc::new(store_raw);
    let initial_settings = store
        .load_settings()
        .unwrap_or_else(|_| store.default_settings());

    let Ok(downloader) = HttpRangeDownloader::new() else {
        std::process::exit(1);
    };
    let sidecars =
        SidecarManager::new(paths.engines_dir.clone(), downloader.clone(), store.clone());
    let vault = DpapiCookieVault::new(&paths.secrets_dir);
    let thumbnails = ThumbnailCache::new(paths.thumbnails_dir.clone(), downloader.clone());
    let rate_limiter = Arc::new(DomainRateLimiter::new(initial_settings.request_delay_ms));

    let provider_ctx = ProviderContext {
        sidecars: sidecars.clone(),
        cookies: vault.clone(),
        thumbnails,
        temp_dir: paths.secrets_dir.clone(),
        rate_limiter,
    };
    let providers = Arc::new(ProviderRegistry::new(provider_ctx));
    let engine = DownloadEngine::new(
        store.clone(),
        downloader,
        sidecars.clone(),
        initial_settings.clamped_concurrency(),
    );

    let app_state = AppState {
        store: store.clone(),
        vault,
        sidecars,
        providers,
        engine: engine.clone(),
    };

    let run_result = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
            if argv.len() > 1 {
                let joined = argv[1..].join("\n");
                let _ = app.emit("app://external-links", joined);
            }
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(app_state)
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "windows")]
                {
                    let dark_pref = match initial_settings.theme_mode {
                        ThemeMode::Dark => Some(true),
                        ThemeMode::Light => Some(false),
                        ThemeMode::System => None,
                    };
                    let _ = window_vibrancy::apply_mica(&window, dark_pref);
                }
            }

            setup_system_tray(app.handle())?;

            // Rehidratar descargas pendientes y puentear eventos (<= 10 Hz) hacia WebView2
            let app_handle = app.handle().clone();
            let eng_clone = engine.clone();
            tauri::async_runtime::spawn(async move {
                let _ = eng_clone.restore_persisted_queue().await;
                let mut rx = eng_clone.subscribe();
                while let Ok(snapshot) = rx.recv().await {
                    let _ = app_handle.emit("download://progress", &snapshot);
                    if snapshot.status == JobStatus::Completed {
                        let is_hidden = app_handle
                            .get_webview_window("main")
                            .and_then(|w| w.is_visible().ok())
                            .is_some_and(|vis| !vis);
                        if is_hidden {
                            let _ = app_handle
                                .notification()
                                .builder()
                                .title("SnapVault · Descarga completada")
                                .body(
                                    snapshot
                                        .final_path
                                        .as_deref()
                                        .unwrap_or("Archivo guardado correctamente."),
                                )
                                .show();
                        }
                    }
                }
            });

            Ok(())
        })
        .on_window_event(move |window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let minimize_pref = state
                    .store
                    .load_settings()
                    .map(|s| s.minimize_to_tray)
                    .unwrap_or(true);
                let active_count = state.engine.active_downloads_count();

                // Minimiza a la bandeja del sistema cuando hay descargas en curso y el ajuste está activo
                if minimize_pref && active_count > 0 {
                    api.prevent_close();
                    let _ = window.hide();
                    let _ = window
                        .app_handle()
                        .notification()
                        .builder()
                        .title("SnapVault sigue descargando")
                        .body(format!(
                            "{active_count} descarga(s) activa(s) en segundo plano en la bandeja del sistema."
                        ))
                        .show();
                } else {
                    state.engine.shutdown();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::detect_supported_urls,
            commands::analyze_urls,
            commands::enqueue_downloads,
            commands::pause_download,
            commands::resume_download,
            commands::cancel_download,
            commands::list_active_downloads,
            commands::search_download_history,
            commands::delete_history_item,
            commands::clear_history,
            commands::get_settings,
            commands::save_settings,
            commands::accept_legal_notice,
            commands::import_cookies_file,
            commands::clear_stored_cookies,
            commands::get_engines_status,
            commands::update_all_engines,
            commands::reveal_in_folder,
            commands::open_downloaded_file,
            commands::open_external_url,
        ])
        .run(tauri::generate_context!());

    if run_result.is_err() {
        std::process::exit(1);
    }
}

fn setup_system_tray(
    app: &tauri::AppHandle,
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let show_item = MenuItem::with_id(app, "show", "Abrir SnapVault", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Salir por completo", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("snapvault-tray")
        .tooltip("SnapVault — Descargador Multimedia")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
            "quit" => {
                let state = app.state::<AppState>();
                state.engine.shutdown();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
                && let Some(win) = tray.app_handle().get_webview_window("main")
            {
                let _ = win.show();
                let _ = win.unminimize();
                let _ = win.set_focus();
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        builder = builder.icon(icon);
    }

    let _ = builder.build(app)?;
    Ok(())
}
