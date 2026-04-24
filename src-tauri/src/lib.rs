mod commands;
mod http;
mod models;
mod providers;
mod services;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Runtime, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use providers::registry::ProviderRegistry;
use services::{app_config_service::AppConfigService, usage_service::UsageService};

const MAIN_WINDOW_LABEL: &str = "main";
const TRAY_OPEN_ID: &str = "tray-open";
const TRAY_QUIT_ID: &str = "tray-quit";
const TOGGLE_SHORTCUT_KEY: &str = "Ctrl+Shift+U";

struct AppState {
    is_quitting: AtomicBool,
}

fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn hide_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let _ = window.hide();
    }
}

fn toggle_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW_LABEL) {
        let is_visible = window.is_visible().unwrap_or(false);
        let is_minimized = window.is_minimized().unwrap_or(false);

        if is_visible && !is_minimized {
            let _ = window.hide();
        } else {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

fn setup_global_shortcut<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyU);
    let toggle_shortcut = shortcut.clone();

    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app, pressed_shortcut, event| {
                if event.state() == ShortcutState::Pressed && pressed_shortcut == &toggle_shortcut {
                    toggle_main_window(app);
                }
            })
            .build(),
    )?;

    app.global_shortcut()
        .register(shortcut)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    println!("global shortcut registered: {TOGGLE_SHORTCUT_KEY}");

    Ok(())
}

fn build_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, TRAY_OPEN_ID, "Abrir", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, TRAY_QUIT_ID, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

    let mut tray_builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("OpenUsage AI")
        .on_menu_event(|app, event| match event.id().as_ref() {
            TRAY_OPEN_ID => show_main_window(app),
            TRAY_QUIT_ID => {
                app.state::<AppState>()
                    .is_quitting
                    .store(true, Ordering::SeqCst);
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
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon().cloned() {
        tray_builder = tray_builder.icon(icon);
    }

    let _tray = tray_builder.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState {
            is_quitting: AtomicBool::new(false),
        })
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let config_service = Arc::new(AppConfigService::new(&app.handle())?);
            let app_config = config_service.get_config()?;
            let provider_registry = Arc::new(ProviderRegistry::new(config_service.clone()));
            let usage_service = Arc::new(UsageService::new(provider_registry.clone()));

            app.manage(config_service);
            app.manage(provider_registry);
            app.manage(usage_service.clone());
            build_tray(&app.handle())?;
            #[cfg(desktop)]
            setup_global_shortcut(&app.handle())?;

            if app_config.local_api_enabled {
                http::start_local_api(usage_service, app_config.local_api_port);
            } else {
                println!("local API disabled by app config");
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != MAIN_WINDOW_LABEL {
                return;
            }

            if let WindowEvent::CloseRequested { api, .. } = event {
                let is_quitting = window
                    .state::<AppState>()
                    .is_quitting
                    .load(Ordering::SeqCst);

                if !is_quitting {
                    api.prevent_close();
                    hide_main_window(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_usage_snapshot,
            commands::get_app_config,
            commands::update_app_config,
            commands::get_app_config_path
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
