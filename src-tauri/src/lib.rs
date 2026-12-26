mod guides;

use std::sync::Arc;

use screen_splitter_core::app::AppCore;
use screen_splitter_core::config::{default_path, ConfigStore};
use screen_splitter_core::model::{ApplyAllResponse, Layout, MonitorState, State, WindowsResponse};
use screen_splitter_core::platform::create_backend;
use screen_splitter_core::VERSION;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, Submenu};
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
    refresh_tray(&app, &core);
    guides::sync(&app, &core);
    Ok(())
}

#[tauri::command]
fn set_language(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    language: String,
) -> Result<(), String> {
    core.set_language(&language)?;
    refresh_tray(&app, &core);
    emit_settings_changed(&app, &core);
    Ok(())
}

#[tauri::command]
fn set_theme(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    theme: String,
) -> Result<(), String> {
    core.set_theme(&theme)?;
    refresh_tray(&app, &core);
    emit_settings_changed(&app, &core);
    Ok(())
}

#[tauri::command]
fn set_monitor_guide_color(
    app: AppHandle,
    core: TauriState<'_, Arc<AppCore>>,
    monitor_id: String,
    color: String,
) -> Result<Vec<MonitorState>, String> {
    let monitors = core.set_monitor_guide_color(&monitor_id, &color)?;
    guides::sync(&app, &core);
    Ok(monitors)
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

struct TrayStrings {
    app_name: &'static str,
    open: &'static str,
    guides: &'static str,
    theme_title: &'static str,
    theme_dark: &'static str,
    theme_light: &'static str,
    language_title: &'static str,
    quit: &'static str,
}

fn tray_strings(language: &str) -> TrayStrings {
    match language {
        "zh-TW" => TrayStrings {
            app_name: "分屏助手",
            open: "開啟設定面板",
            guides: "在螢幕上顯示分割虛線",
            theme_title: "主題",
            theme_dark: "深色",
            theme_light: "淺色",
            language_title: "介面語言",
            quit: "結束",
        },
        "en" => TrayStrings {
            app_name: "Screen Splitter",
            open: "Open Settings",
            guides: "Show split guides",
            theme_title: "Theme",
            theme_dark: "Dark",
            theme_light: "Light",
            language_title: "Language",
            quit: "Quit",
        },
        "ja" => TrayStrings {
            app_name: "画面分割ツール",
            open: "設定を開く",
            guides: "画面上に分割ガイドを表示",
            theme_title: "テーマ",
            theme_dark: "ダーク",
            theme_light: "ライト",
            language_title: "表示言語",
            quit: "終了",
        },
        "es" => TrayStrings {
            app_name: "Divisor de pantalla",
            open: "Abrir configuración",
            guides: "Mostrar guías de división",
            theme_title: "Tema",
            theme_dark: "Oscuro",
            theme_light: "Claro",
            language_title: "Idioma",
            quit: "Salir",
        },
        _ => TrayStrings {
            app_name: "分屏助手",
            open: "打开设置面板",
            guides: "在屏幕上显示分屏虚线",
            theme_title: "主题",
            theme_dark: "深色",
            theme_light: "浅色",
            language_title: "界面语言",
            quit: "退出",
        },
    }
}

fn tray_tooltip(language: &str) -> String {
    format!("{} v{}", tray_strings(language).app_name, VERSION)
}

fn build_tray_menu<R: tauri::Runtime>(
    app: &AppHandle<R>,
    language: &str,
    show_guides: bool,
    theme: &str,
) -> tauri::Result<Menu<R>> {
    let s = tray_strings(language);
    let version_item = MenuItem::with_id(
        app,
        "version",
        format!("{} v{}", s.app_name, VERSION),
        false,
        None::<&str>,
    )?;
    let open_item = MenuItem::with_id(app, "open", s.open, true, None::<&str>)?;
    let guides_item =
        CheckMenuItem::with_id(app, "guides", s.guides, true, show_guides, None::<&str>)?;

    let dark_item = CheckMenuItem::with_id(
        app,
        "theme:dark",
        s.theme_dark,
        true,
        theme == "dark",
        None::<&str>,
    )?;
    let light_item = CheckMenuItem::with_id(
        app,
        "theme:light",
        s.theme_light,
        true,
        theme == "light",
        None::<&str>,
    )?;
    let theme_menu = Submenu::with_id_and_items(
        app,
        "theme",
        s.theme_title,
        true,
        &[&dark_item, &light_item],
    )?;

    let zh_cn = CheckMenuItem::with_id(
        app,
        "lang:zh-CN",
        "简体中文",
        true,
        language == "zh-CN",
        None::<&str>,
    )?;
    let zh_tw = CheckMenuItem::with_id(
        app,
        "lang:zh-TW",
        "繁體中文",
        true,
        language == "zh-TW",
        None::<&str>,
    )?;
    let en = CheckMenuItem::with_id(
        app,
        "lang:en",
        "English",
        true,
        language == "en",
        None::<&str>,
    )?;
    let ja = CheckMenuItem::with_id(
        app,
        "lang:ja",
        "日本語",
        true,
        language == "ja",
        None::<&str>,
    )?;
    let es = CheckMenuItem::with_id(
        app,
        "lang:es",
        "Español",
        true,
        language == "es",
        None::<&str>,
    )?;
    let language_menu = Submenu::with_id_and_items(
        app,
        "language",
        s.language_title,
        true,
        &[&zh_cn, &zh_tw, &en, &ja, &es],
    )?;

    let quit_item = MenuItem::with_id(app, "quit", s.quit, true, None::<&str>)?;
    Menu::with_items(
        app,
        &[
            &version_item,
            &open_item,
            &guides_item,
            &theme_menu,
            &language_menu,
            &quit_item,
        ],
    )
}

fn refresh_tray(app: &AppHandle, core: &AppCore) {
    let language = core.language();
    let Ok(menu) = build_tray_menu(app, &language, core.show_guides(), &core.theme()) else {
        return;
    };
    if let Some(tray) = app.tray_by_id("main-tray") {
        let _ = tray.set_menu(Some(menu));
        let _ = tray.set_tooltip(Some(tray_tooltip(&language)));
    }
}

#[derive(Clone, serde::Serialize)]
struct SettingsChanged {
    language: String,
    theme: String,
}

fn emit_settings_changed(app: &AppHandle, core: &AppCore) {
    let _ = app.emit(
        "settings:changed",
        SettingsChanged {
            language: core.language(),
            theme: core.theme(),
        },
    );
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

            let language = core.language();
            let theme = core.theme();
            let menu = build_tray_menu(app.handle(), &language, show_guides, &theme)?;
            let tooltip = tray_tooltip(&language);

            let mut builder = TrayIconBuilder::with_id("main-tray")
                .tooltip(&tooltip)
                .menu(&menu)
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if let Some(language) = id.strip_prefix("lang:") {
                        let core = app.state::<Arc<AppCore>>();
                        if core.set_language(language).is_ok() {
                            refresh_tray(app, &core);
                            emit_settings_changed(app, &core);
                        }
                        return;
                    }
                    if let Some(theme) = id.strip_prefix("theme:") {
                        let core = app.state::<Arc<AppCore>>();
                        if core.set_theme(theme).is_ok() {
                            refresh_tray(app, &core);
                            emit_settings_changed(app, &core);
                        }
                        return;
                    }
                    match id {
                        "open" => show_main(app),
                        "guides" => {
                            let core = app.state::<Arc<AppCore>>();
                            let next = !core.show_guides();
                            if core.set_show_guides(next).is_ok() {
                                refresh_tray(app, &core);
                                guides::sync(app, &core);
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    }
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
            set_language,
            set_theme,
            set_monitor_guide_color,
            guides_payload,
            request_permission
        ])
        .run(tauri::generate_context!())
        .expect("error while running screen-splitter");
}
