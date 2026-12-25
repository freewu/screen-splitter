use std::sync::Arc;

use screen_splitter_core::app::AppCore;
use screen_splitter_core::config::{default_path, ConfigStore};
use screen_splitter_core::model::{ApplyAllResponse, Layout, MonitorState, State, WindowsResponse};
use screen_splitter_core::platform::create_backend;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State as TauriState, WindowEvent};

#[tauri::command]
fn get_state(core: TauriState<'_, Arc<AppCore>>) -> State {
    core.state()
}

#[tauri::command]
fn get_windows(core: TauriState<'_, Arc<AppCore>>) -> WindowsResponse {
    core.windows()
}

#[tauri::command]
fn set_layout(
    core: TauriState<'_, Arc<AppCore>>,
    monitor_id: String,
    layout: Layout,
) -> Result<MonitorState, String> {
    core.set_layout(&monitor_id, layout)
}

#[tauri::command]
fn apply_all(
    core: TauriState<'_, Arc<AppCore>>,
    layout: Layout,
) -> Result<ApplyAllResponse, String> {
    core.apply_all(layout)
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
fn set_snap_on_drag(core: TauriState<'_, Arc<AppCore>>, enabled: bool) -> Result<(), String> {
    core.set_snap_on_drag(enabled)
}

#[tauri::command]
fn request_permission(core: TauriState<'_, Arc<AppCore>>) {
    core.request_permission();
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
            let _ = core.start_drag_watch();
            app.manage(core);

            let open_item = MenuItem::with_id(app, "open", "打开设置面板", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

            let mut builder = TrayIconBuilder::with_id("main-tray")
                .tooltip("分屏助手 · Screen Splitter")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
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
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            get_windows,
            set_layout,
            apply_all,
            snap_window,
            set_snap_on_drag,
            request_permission
        ])
        .run(tauri::generate_context!())
        .expect("error while running screen-splitter");
}
