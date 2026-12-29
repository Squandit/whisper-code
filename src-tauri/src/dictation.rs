use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde_json::json;
use std::env::consts;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use whisper_rs::WhisperVadParams;
use whisper_rs::{
    FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState,
};
use serde_json;

const MODEL_PATH: &str = "../models/ggml-base.en.bin";

pub fn start() {
    whisper_rs::install_logging_hooks();
    let host = cpal::default_host();
    let microphone = host
        .default_input_device()
        .expect("no microphone available");
    let config = microphone.default_input_config().unwrap();
    println!("{config:?}");

    let context = WhisperContext::new_with_params(MODEL_PATH, WhisperContextParameters::default())
        .expect("Unable to create context!");
    let mut state = WhisperContext::create_state(&context).expect("Unable to create state!");

    let mut vad_params = WhisperVadParams::new();
    vad_params.set_threshold(0.05);
    vad_params.set_min_speech_duration(1000);
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    thread::spawn(move || {});
    let stream = microphone
        .build_input_stream(
            config.config(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                tx.send(data.to_vec()).ok();
            },
            |err| eprintln!("mic error: {err}"),
            None,
        )
        .expect("couldn't open mic");
    stream.play().expect("couldn't start mic");
    let mut recording: Vec<f32> = Vec::new();
    let mut pauses: u32 = 0;
    let mut has_talked = false;
    loop {
        match rx.recv() {
            Ok(segment) => {
                recording.extend(&segment);
                let length = segment.len();
                let average_val = segment.iter().map(|segment| segment.abs()).sum::<f32>();
                let average = average_val / length as f32;
                if average <= 0.01 {
                    pauses += 1;
                } else {
                    pauses = 0;
                    has_talked = true;
                }
                if pauses >= 47 {
                    if has_talked == true {
                        let vec = vec_48_to_16(
                            &recording,
                            config.sample_rate(),
                            config.channels() as u32,
                        );
                        let speech = vec_to_string(&vec, &mut state);
                        let code = words_to_code(speech);
                        type_words(code);
                        has_talked = false;
                    }
                    recording = Vec::new();
                    pauses = 0;
                }
            }
            Err(e) => {
                eprintln!("Error: {e}");
            }
        }
    }
}

fn vec_to_string(vec: &Vec<f32>, state: &mut WhisperState) -> String {
    let mut sentence: String = String::new();
    let params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    match state.full(params, &vec) {
        Ok(_) => {
            for word in state.as_iter() {
                sentence.push_str(&word.to_string());
            }
        }
        Err(e) => {
            eprintln!("Error: {e}");
        }
    }
    sentence
}

fn vec_48_to_16(sample: &Vec<f32>, sample_rate: u32, channels: u32) -> Vec<f32> {
    let mut new: Vec<f32> = Vec::new();
    let division = sample_rate / 16000 * channels;
    for vec in sample.chunks_exact(division as usize) {
        let average: f32 = vec.iter().sum();
        new.push(average / division as f32);
    }
    new
}

fn type_words(string: String) {
    match consts::OS {
        "windows" => {
            eprintln!("Unsupported operating system")
        }
        "macos" => {
            eprintln!("Unsupported operating system")
        }
        "linux" => match Command::new("wtype").arg(string).status() {
            Ok(_) => {
                return;
            }
            Err(e) => {
                eprintln!("Could not execute command! {e}")
            }
        },
        _ => {
            eprintln!("Unknown operating system");
        }
    }
}

fn words_to_code(string: String) -> String {
    let body = json!({
        "model": "speech-to-rust",
        "messages": [{"role": "user", "content": string}],
        "stream": false,
        "think": false
    });
    let reply: serde_json::Value = reqwest::blocking::Client::new()
        .post("http://localhost:11434/api/chat")
        .json(&body)
        .send()
        .expect("Unable to send request!")
        .json()
        .expect("Bad reply");
    println!("{reply:?}");

    let code = reply["message"].as_str().expect("No reply message");
    println!("{code}");
    code.to_string()
}
