//! Fileso for Android (`README.md`): the web app in a web view, and next to it `fileso-phone`,
//! which serves the files of the phone and of its connections to that page and to nobody else.
#![cfg(target_os = "android")]

mod background;
mod commands;
mod device;

use fileso_core::{Environment, LogLevel};
use fileso_logger::LoggerOptions;

#[tauri::mobile_entry_point]
pub fn run() {
    // Tauri sends the standard output to the log of the phone.
    let _ = fileso_logger::init(LoggerOptions {
        environment: Environment::Production,
        level: LogLevel::Info,
    });
    tauri::Builder::default()
        .plugin(device::plugin())
        .manage(commands::Files::default())
        .invoke_handler(tauri::generate_handler![
            commands::allow_network,
            commands::connect,
            commands::leave,
            commands::open_access_settings,
            commands::open_file,
            commands::share_files,
        ])
        .run(tauri::generate_context!())
        .expect("the app starts with its bundled configuration");
}
