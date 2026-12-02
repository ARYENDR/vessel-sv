use std::{
    fs::File,
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use rodio::{Decoder, DeviceSinkBuilder, Player};
use serde::Serialize;
use tauri::{AppHandle, Emitter, EventLoopMessage, State, Wry, ipc::Channel};

use crate::{
    audiosys::audio::VesAudio,
    vessel_fs::cache::{get_cache_by_key, set_cache},
};

enum Message {
    Ready(String),
    Play(),
    PlayPause,
    Stop,
    Seek(f64),
    Set(f64),
    SetVolume(f32),
}

// this took me days of documentation and i am proud of it aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
pub struct AudTx(Mutex<mpsc::Sender<Message>>);

pub fn spawn_audio_thread(app: &AppHandle) -> AudTx {
    let (tx, rx) = mpsc::channel::<Message>();

    let app = app.clone();

    thread::spawn(move || {
        let sink = DeviceSinkBuilder::open_default_sink().expect("fail to open sink");
        let player = Player::connect_new(&sink.mixer());

        loop {
            if player.empty() {
                app.emit("is_playing", false);
                app.emit("nothing", true);
                println!("end");
            }
            app.emit("stamp", player.get_pos().as_secs_f64()).unwrap();
            // println!("{}", player.get_pos().as_secs_f64());
            thread::sleep(Duration::from_millis(200));
            if let Ok(msg) = rx.try_recv() {
                let volume: f32 = get_cache_by_key("volume").trim().parse().unwrap();
                match msg {
                    Message::Play() => {
                        player.play();
                        app.emit("is_playing", true).unwrap();
                    }
                    Message::Ready(path) => {
                        player.set_volume(1.0);
                        player.try_seek(Duration::from_millis(0));
                        let path = path.replace("\"", "");
                        let file = match File::open(&path) {
                            Ok(f) => f,
                            Err(e) => {
                                println!("can't open: {}", e);
                                continue;
                            }
                        };
                        match Decoder::try_from(file) {
                            Ok(source) => {
                                player.clear();
                                player.append(source);
                                player.set_volume(volume);
                                // player.play();
                                set_cache("last_played", &path.as_str());
                                println!("playing");
                                // app.emit("is_playing", true).unwrap();
                                app.emit("currently_playing", VesAudio::get(&path));
                            }
                            Err(e) => {
                                println!("can't decode: {}", e);
                                println!("played wrong");
                            }
                        }
                    }
                    Message::PlayPause => {
                        match player.is_paused() {
                            false => {
                                while player.volume() > 0.0 {
                                    player.set_volume(player.volume() - 0.01);
                                    thread::sleep(Duration::from_millis(5));
                                }
                                player.pause();
                                player.set_volume(volume);
                                app.emit("is_playing", false);
                            }
                            true => {
                                app.emit("is_playing", true);
                                player.set_volume(0.0);
                                player.play();
                                while player.volume() < volume {
                                    player.set_volume(player.volume() + 0.01);
                                    thread::sleep(Duration::from_millis(5));
                                }
                                player.set_volume(volume);
                            }
                        }
                        println!("{}", player.is_paused());
                    }
                    Message::Stop => player.clear(),
                    Message::Seek(d) => {
                        if d.is_sign_negative() {
                            let d = d * -1.0;
                            if player.get_pos().clone().as_secs_f64() - d < 0.0 {
                                player.try_seek(Duration::from_secs_f64(0.0)).unwrap();
                            } else {
                                player
                                    .try_seek(player.get_pos() - Duration::from_secs_f64(d))
                                    .unwrap();
                            }
                        } else {
                            player
                                .try_seek(player.get_pos() + Duration::from_secs_f64(d))
                                .unwrap();
                        }
                    }
                    Message::Set(d) => {
                        player.try_seek(Duration::from_secs_f64(d));
                    }
                    Message::SetVolume(d) => {
                        set_cache("volume", d.to_string().as_str());
                        player.set_volume(d);
                        println!("{}", d);
                    }
                }
            } else {
                continue;
            }
        }
    });

    AudTx(Mutex::new(tx))
}

#[tauri::command]
pub fn playback(
    message: String,
    path: Option<String>,
    duration: Option<f64>,
    audio: State<'_, AudTx>,
    volume: Option<f32>,
) -> Result<(), String> {
    let cmd = match message.as_str() {
        "Ready" => Message::Ready(path.ok_or("Path needed to set audio")?),
        "Play" => Message::Play(),
        "PlayPause" => Message::PlayPause,
        "Stop" => Message::Stop,
        "Seek" => Message::Seek(duration.ok_or(0.0).unwrap()),
        "Set" => Message::Set(duration.ok_or(0.0).unwrap()),
        "SetVolume" => Message::SetVolume(volume.ok_or(1.0).unwrap()),
        other => return Err(format!("unknown playback message: {other}")),
    };
    audio.0.lock().unwrap().send(cmd).map_err(|e| e.to_string())
}
