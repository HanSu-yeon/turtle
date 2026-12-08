use tauri::{
    menu::{CheckMenuItemBuilder, Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, WindowEvent,
};

const MAIN_WINDOW: &str = "main";
const OVERLAY_WINDOW: &str = "overlay";

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let detection_toggle = CheckMenuItemBuilder::with_id("toggle_detection", "자세 감지")
                .checked(true)
                .build(app)?;
            let show_window = MenuItem::with_id(app, "show", "창 보이기", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let quit = MenuItem::with_id(app, "quit", "꼬북이 종료", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&detection_toggle, &show_window, &separator, &quit])?;

            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "show" => show_main_window(app),
                    "quit" => app.exit(0),
                    "toggle_detection" => {
                        let enabled = detection_toggle.is_checked().unwrap_or(true);
                        let _ = app.emit("posture-detection-toggled", enabled);
                    }
                    _ => {}
                })
                .build(app)?;

            // The overlay window covers the whole primary monitor so its React
            // content can anchor the turtle card to the bottom-right corner
            // with plain CSS instead of us having to track window geometry.
            // It stays click-through so it never blocks the app underneath.
            if let Some(overlay) = app.get_webview_window(OVERLAY_WINDOW) {
                if let Ok(Some(monitor)) = overlay.primary_monitor() {
                    let _ = overlay.set_size(*monitor.size());
                    let _ = overlay.set_position(*monitor.position());
                }
                let _ = overlay.set_ignore_cursor_events(true);
                // Resizing/repositioning right after creation has been observed to
                // leave the window never actually ordered onto the screen on macOS
                // (its WebView keeps rendering — visible to per-window capture APIs
                // regardless of on-screen state — but nothing is composited for the
                // user to see). Re-assert on-top + visible explicitly so it actually
                // gets drawn.
                let _ = overlay.set_always_on_top(true);
                let _ = overlay.show();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            // Keep 꼬북이 (and its webcam/pose-detection loop) running in the
            // background instead of quitting when the debug window is closed —
            // this is what lets the tray's "자세 감지" toggle mean anything.
            if window.label() == MAIN_WINDOW {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    // Tell the main window it's going away so it releases its
                    // camera — on macOS the overlay can't get frames while the
                    // main window still holds it (see MAIN_CAMERA_STOPPED_EVENT
                    // in src/lib/overlayEvents.ts).
                    let _ = window.emit("main-window-hidden", ());
                    window.hide().ok();
                    api.prevent_close();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, _event| {
            // Clicking the Dock icon (or launching the app again) brings the
            // main window back after it was closed. The tray icon alone isn't
            // enough: on notched MacBooks with a crowded menu bar it can end up
            // hidden behind the notch, leaving no way to reopen the window.
            #[cfg(target_os = "macos")]
            {
                if let tauri::RunEvent::Reopen { .. } = _event {
                    show_main_window(_app);
                }
            }
        });
}
