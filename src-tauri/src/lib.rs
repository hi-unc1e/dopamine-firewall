mod commands;
mod state;
mod storage;

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WindowEvent,
};

pub struct AppState {
    pub gate: Mutex<state::Gate>,
    pub store: storage::Store,
    pub save_warning: AtomicBool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let (store, sessions, config) = storage::Store::open(dir);
            let gate = state::Gate::new(config, sessions, commands::now_ms());
            app.manage(AppState {
                gate: Mutex::new(gate),
                store,
                save_warning: AtomicBool::new(false),
            });

            let show = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
            let seal = MenuItem::with_id(app, "seal", "提前封闭", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &seal, &quit])?;
            TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().expect("缺少窗口图标").clone())
                .tooltip("多巴胺隔离防火墙")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "seal" => commands::tray_seal(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::start_intake,
            commands::cancel_intake,
            commands::begin_writing,
            commands::heartbeat,
            commands::complete,
            commands::abandon,
            commands::seal_early,
            commands::get_config,
            commands::set_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
