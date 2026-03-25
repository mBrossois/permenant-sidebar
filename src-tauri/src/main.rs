// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Emitter;
use tauri::Manager;
use mouse_position::mouse_position::Mouse;

fn main() {
    tauri::Builder::default()
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                window.hide().unwrap();
            }
        })
        .setup(|app| {
            let is_open = false;
            let app_handle = app.handle().clone();
            let window = app.get_webview_window("main").unwrap();
            let window_clone = window.clone(); // clone before the thread
            let monitor = window.current_monitor().unwrap().unwrap();
            let scale_factor = monitor.scale_factor();
            let sceen_width_no_scale = monitor.size().width as f64;
            let screen_width = sceen_width_no_scale / scale_factor;

            window.set_always_on_top(true)?;
            window.set_ignore_cursor_events(true)?;

            std::thread::spawn(move || {
            let mut last_mouse_x_initial = false;
            let mut last_mouse_y_initial = false;

            struct Size {
                width: u32,
                height: u32,
            }
            let size_side_panel = Size {width: 48, height: 316};
            // set_window_position(&window_clone, &monitor, scale_factor, 2);
            loop {
                match Mouse::get_mouse_position() {
                    Mouse::Position { x, y} => {
                        let pos_y_hover_bar = (100 + 40);
                        let height_hover_bar = 48;
                        let mouse_x_initial = x as f64 >= screen_width - 5.0;
                        let mouse_y = y > pos_y_hover_bar && y < height_hover_bar + pos_y_hover_bar ;

                        if(!is_open && mouse_x_initial != last_mouse_x_initial && mouse_y != last_mouse_y_initial) {
                            let _ = app_handle.emit("mouse-at-edge", mouse_x_initial);

                            // Restore normal interaction
                            if let Err(e) = window_clone.set_ignore_cursor_events(false) {
                                eprintln!("Failed to set cursor events: {}", e);
                            }

                            // Force the window to have focus
                            if let Err(e) = window_clone.set_focus() {
                                eprintln!("Failed to set focus: {}", e);
                            }
                            

                            last_mouse_x_initial = mouse_x_initial; 
                            last_mouse_y_initial = mouse_y;
                        }
                    }
                    Mouse::Error => {
                        println!("Failed to get mouse position");
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
                }
            });


            window.set_position(tauri::PhysicalPosition::new(
                (sceen_width_no_scale - 320.0 * scale_factor) as i32,
                280,
            ))?;

            window.on_window_event(move |event| {
                match event {
                    tauri::WindowEvent::Focused(focused) => {
                        println!("Window focused: {}", focused);
                    }
                    tauri::WindowEvent::Moved(position) => {
                        println!("Window moved to: {:?}", position);
                    }
                    tauri::WindowEvent::Destroyed => {
                        println!("Window DESTROYED");
                    }
                    tauri::WindowEvent::CloseRequested { .. } => {
                        println!("Close requested");
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app_handle, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                api.prevent_exit();
            }
        });
}