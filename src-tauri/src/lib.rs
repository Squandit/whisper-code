use cpal::device_description::DeviceDirection;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};
use std::fs;
use tauri::Manager;
use serde_json::json;

mod dictation;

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
fn get_input_volume(app: AppHandle, mic: String) {
    let host = cpal::default_host();
    let devices = host
        .input_devices()
        .expect("Unable to scan for input devices!");
    let microphone = devices
        .into_iter()
        .find(|devices| {
            devices.to_string() == mic
                && devices
                    .description()
                    .expect("couldn't read the mic info")
                    .direction()
                    == DeviceDirection::Input
        })
        .expect("Couldn't find your microphone.");
    let config = microphone.default_input_config().unwrap();
    let stream = microphone
        .build_input_stream(
            config.config(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                let average_val = data.iter().map(|data: &f32| data.abs()).sum::<f32>();
                let average = ((average_val.abs() * 8000.0) / data.len() as f32).min(100.0);
                app.emit("mic-level", average).ok();
            },
            |err| eprintln!("mic error: {err}"),
            None,
        )
        .expect("couldn't open mic");
    stream.play().expect("unable to start mic");
    std::mem::forget(stream);
}


#[tauri::command]
fn set_preferences(
    dictation: String, 
    speech: String, 
    microphone_mode: String, 
    microphone: String, 
    app: AppHandle,
    name: String) {
    let folder = app.path().config_dir().expect("no config folder").join("whisper-code");
    fs::create_dir_all(&folder).expect("couldn't make folder");
    let file = folder.join("settings.json");

    let settings = json!({
        "dictation_mode": dictation,
        "speech_mode": speech,
        "microphone_mode": microphone_mode,
        "microphone_select": microphone,
        "name": name
    }).to_string();

    fs::write(file, settings).expect("Unable to write to settings file!");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_mics, get_input_volume, set_preferences])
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
