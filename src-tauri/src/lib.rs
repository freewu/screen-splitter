mod guides;

use std::sync::Arc;

use screen_splitter_core::app::AppCore;
use screen_splitter_core::config::{default_path, ConfigStore};
use screen_splitter_core::model::{ApplyAllResponse, Layout, MonitorState, State, WindowsResponse};
use screen_splitter_core::platform::create_backend;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State as TauriState, WindowEvent};

#[tauri::command]
fn get_state(core: TauriState<'_, Arc<AppCore>>) -> State {
    // Read-only: guide overlays are synced explicitly by setup and by every
    // mutating command. Never touch windows here: doing so re-enters the
    // main thread while setup is still creating overlay webviews and deadlocks.
    core.state()
}

#[tauri::command]
fn get_windows(core: TauriState<'_, Arc<AppCore>>) -> WindowsResponse {
    core.windows()
}

#[tauri::command]
fn set_layout(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    monitor_id: String,
    layout: Layout,
) -> Result<MonitorState, String> {
    let res = core.set_layout(&monitor_id, layout)?;
    guides::sync(&app, &core);
    Ok(res)
}

#[tauri::command]
fn apply_all(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    layout: Layout,
) -> Result<ApplyAllResponse, String> {
    let res = core.apply_all(layout)?;
    guides::sync(&app, &core);
    Ok(res)
}

#[tauri::command]
fn snap_window(
    core: TauriState<'_, Arc<AppCore>>,
    window_id: String,
    monitor_id: String,
    zone_index: usize,
) -> Result<(), String> {
    core.snap_window(&window_id, &monitor_id, zone_index)
}

#[tauri::command]
fn set_monitor_enabled(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    monitor_id: String,
    enabled: bool,
) -> Result<Vec<MonitorState>, String> {
    let res = core.set_monitor_enabled(&monitor_id, enabled)?;
    guides::sync(&app, &core);
    Ok(res)
}

#[tauri::command]
fn set_monitor_guides(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    monitor_id: String,
    enabled: bool,
) -> Result<Vec<MonitorState>, String> {
    let res = core.set_monitor_guides(&monitor_id, enabled)?;
    guides::sync(&app, &core);
    Ok(res)
}

#[tauri::command]
fn set_snap_on_drag(core: TauriState<'_, Arc<AppCore>>, enabled: bool) -> Result<(), String> {
    core.set_snap_on_drag(enabled)
}

#[tauri::command]
fn set_show_guides(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    enabled: bool,
) -> Result<(), String> {
    core.set_show_guides(enabled)?;
    set_guides_checked(&app, enabled);
    guides::sync(&app, &core);
    Ok(())
}

#[tauri::command]
fn guides_payload(core: TauriState<'_, Arc<AppCore>>) -> guides::GuidePayload {
    let monitors = core.monitor_states().unwrap_or_default();
    guides::payload_for(&monitors, core.show_guides())
}

#[tauri::command]
fn request_permission(core: TauriState<'_, Arc<AppCore>>) {
    core.request_permission();
}

fn set_guides_checked(app: &AppHandle, checked: bool) {
    if let Some(menu) = app.menu() {
        if let Some(item) = menu.get("guides") {
            if let Some(check) = item.as_check_menuitem() {
                let _ = check.set_checked(checked);
            }
        }
    }
}

fn show_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .setup(|app| {
            let core = Arc::new(AppCore::new(
                ConfigStore::load(default_path()),
                create_backend(),
            ));
            // Register managed state before any window/webview can invoke commands.
            app.manage(Arc::clone(&core));
            let _ = core.start_drag_watch();
            let flash_handle = app.handle().clone();
            core.set_guide_hook(move |monitor, zone| {
                let _ = flash_handle.emit(
                    guides::FLASH_EVENT,
                    guides::GuideFlash {
                        monitor: monitor.to_string(),
                        zone,
                    },
                );
            });
            let show_guides = core.show_guides();
            guides::sync(app.handle(), &core);

            let open_item = MenuItem::with_id(app, "open", "打开设置面板", true, None::<&str>)?;
            let guides_item = CheckMenuItem::with_id(
                app,
                "guides",
                "在屏幕上显示分屏虚线",
                true,
                show_guides,
                None::<&str>,
            )?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &guides_item, &quit_item])?;

            let mut builder = TrayIconBuilder::with_id("main-tray")
                .tooltip("分屏助手 · Screen Splitter")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "guides" => {
                        let core = app.state::<Arc<AppCore>>();
                        let next = !core.show_guides();
                        if core.set_show_guides(next).is_ok() {
                            set_guides_checked(app, next);
                            guides::sync(app, &core);
                        }
                    }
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
                        show_main(tray.app_handle());
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }
            #[cfg(not(target_os = "macos"))]
            {
                builder = builder.show_menu_on_left_click(false);
            }
            builder.build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            get_windows,
            set_layout,
            set_monitor_enabled,
            set_monitor_guides,
            apply_all,
            snap_window,
            set_snap_on_drag,
            set_show_guides,
            guides_payload,
            request_permission
        ])
        .run(tauri::generate_context!())
        .expect("error while running screen-splitter");
}
