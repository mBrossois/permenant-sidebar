// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Emitter;
use tauri::Manager;
use mouse_position::mouse_position::Mouse;
use std::sync::atomic::{AtomicBool, Ordering};

static IS_OPEN: AtomicBool = AtomicBool::new(false);

#[tauri::command]
fn close_sidepanel(window: tauri::Window) {
    IS_OPEN.store(false, Ordering::Relaxed);
    window.set_ignore_cursor_events(true);
    println!("Closing sidepanel");
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![close_sidepanel])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                window.hide().unwrap();
            }
        })
        .setup(|app| {
            let app_handle = app.handle().clone();
            let window = app.get_webview_window("main").unwrap();
            let window_clone = window.clone(); // clone before the thread
            // Get the primary monitor 
            let monitor = window.primary_monitor().unwrap().unwrap();
            let scale_factor = monitor.scale_factor();
            let sceen_width_no_scale = monitor.size().width as f64;
            let screen_width = sceen_width_no_scale / scale_factor;

            // Get the focused monitor 
            let monitor_focused = window.current_monitor().unwrap().unwrap();
            let scale_factor_focused = monitor_focused.scale_factor();
            let sceen_width_no_scale_focused = monitor_focused.size().width as f64;
            let screen_width_focused = sceen_width_no_scale_focused / scale_factor_focused;

            struct WindowPosition {
                x: i32,
                y: i32,
            }

            let window_position = if(scale_factor > scale_factor_focused) {
                WindowPosition {
                    x: ((sceen_width_no_scale - 320.0 * scale_factor) as i32) / scale_factor as i32,
                    y: 280 / scale_factor as i32,
                }
            } else {
                WindowPosition {
                    x: (sceen_width_no_scale_focused - 320.0 * scale_factor_focused) as i32,
                    y: 280,
                }
            };
            
            window.set_always_on_top(true)?;
            window.set_ignore_cursor_events(true)?;

            std::thread::spawn(move || {
            struct Size {
                width: u32,
                height: u32,
            }
            let size_side_panel = Size {width: 56, height: 316};
            loop {
                match Mouse::get_mouse_position() {
                    Mouse::Position { x, y} => {
                        let pos_y_hover_bar = (100 + 40);
                        let height_hover_bar = 48;
                        let mouse_x_initial = x as f64 >= screen_width - 5.0;
                        let mouse_y = y > pos_y_hover_bar && y < height_hover_bar + pos_y_hover_bar ;

                        if(!IS_OPEN.load(Ordering::Relaxed) && mouse_x_initial && mouse_y) {
                            IS_OPEN.store(true, Ordering::Relaxed);
                            println!("Mouse at edge, opening sidepanel");
                            let _ = app_handle.emit("mouse-at-edge", mouse_x_initial);

                            // Restore normal interaction
                            if let Err(e) = window_clone.set_ignore_cursor_events(false) {
                                eprintln!("Failed to set cursor events: {}", e);
                            }

                            // Force the window to have focus
                            if let Err(e) = window_clone.set_focus() {
                                eprintln!("Failed to set focus: {}", e);
                            }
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
                window_position.x,
                window_position.y,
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