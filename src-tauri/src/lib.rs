use cpal::device_description::DeviceDirection;
use cpal::traits::{DeviceTrait, HostTrait};

#[tauri::command]
fn get_mics() -> Vec<String> {
    let mut mics = Vec::new();
    let host = cpal::default_host();
    let devices = host.input_devices().expect("couldn't get mics");
    for device in devices {
        let info = device.description().expect("no description");
        if info.direction() == DeviceDirection::Input {
            mics.push(device.to_string());
        }
    }
    mics
}

#[tauri::command]
fn get_input_volume() -> Vec<String> {
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_mics])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
