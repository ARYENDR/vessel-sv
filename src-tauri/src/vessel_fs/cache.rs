use std::fs;

use toml::Table;

use crate::audiosys::audio::VesAudio;

/// checks if dir exists, create dir. check if file exists, create file
pub fn cache_control() -> Result<(), String> {
    let project_dir = directories::ProjectDirs::from("org", "vxil", "vessel")
        .expect("home not found, how do you manage this");

    // config
    if let Ok(_) = fs::create_dir(project_dir.config_dir()) {
        fs::write(project_dir.clone().config_dir().join("vesconfig.toml"), "")
            .expect("fail to create file");
    } else if !fs::exists(project_dir.config_dir().join("vesconfig.toml")).expect("fail to check") {
        fs::write(project_dir.clone().config_dir().join("vesconfig.toml"), "")
            .expect("fail to create file");
    }

    // cache
    if let Ok(_) = fs::create_dir(project_dir.cache_dir()) {
        fs::write(project_dir.clone().cache_dir().join("vescache.toml"), "")
            .expect("fail to create file");
    } else if !fs::exists(project_dir.cache_dir().join("vescache.toml")).expect("fail to check") {
        fs::write(project_dir.clone().cache_dir().join("vescache.toml"), "")
            .expect("fail to create file");
    }

    cache_init();

    Ok(())
}

pub fn cache_init() {
    let mut cache_toml = get_cache();
    if !cache_toml.contains_key("volume") {
        set_cache("volume", "1.0");
    }
}

#[tauri::command]
pub fn set_config(k: &str, v: &str) {
    let project_dir = directories::ProjectDirs::from("org", "vxil", "vessel")
        .expect("home not found, digitally homeless, i see...");
    let mut cache_toml = get_config();
    cache_toml.insert(k.to_string(), toml::Value::String(v.to_string()));
    let cache_str = toml::to_string(&cache_toml).unwrap();
    fs::write(project_dir.config_dir().join("vesconfig.toml"), cache_str).expect("fail to write");
}

fn get_config() -> Table {
    let project_dir =
        directories::ProjectDirs::from("org", "vxil", "vessel").expect("no home found... weird...");
    let toml_str = fs::read_to_string(project_dir.config_dir().join("vesconfig.toml")).unwrap();
    let cache_toml: Table = toml::from_str(toml_str.as_str()).unwrap();
    cache_toml
}

#[tauri::command]
pub fn get_config_by_key(k: &str) -> String {
    let toml_cache = get_config();
    if let Some(val) = toml_cache.get(k) {
        let value_str = val.to_string();
        value_str
    } else {
        String::from("")
    }
}

#[tauri::command]
pub fn set_cache(k: &str, v: &str) {
    let project_dir = directories::ProjectDirs::from("org", "vxil", "vessel")
        .expect("home not found, digitally homeless, i see...");
    let mut cache_toml = get_cache();
    if let Ok(v) = v.trim().parse::<f32>() {
        cache_toml.insert(k.to_string(), toml::Value::Float(v as f64));
    } else {
        cache_toml.insert(k.to_string(), toml::Value::String(v.to_string()));
    }
    let cache_str = toml::to_string(&cache_toml).unwrap();
    fs::write(project_dir.cache_dir().join("vescache.toml"), cache_str).expect("fail to write");
}

fn get_cache() -> Table {
    let project_dir =
        directories::ProjectDirs::from("org", "vxil", "vessel").expect("no home found... weird...");
    let toml_str = fs::read_to_string(project_dir.cache_dir().join("vescache.toml")).unwrap();
    let cache_toml: Table = toml::from_str(toml_str.as_str()).unwrap();
    cache_toml
}

#[tauri::command]
pub fn get_cache_by_key(k: &str) -> String {
    let toml_cache = get_cache();
    if let Some(val) = toml_cache.get(k) {
        let value_str = val.to_string();
        value_str
    } else {
        String::from("")
    }
}

#[tauri::command]
pub fn get_vesaudio(path: String) -> VesAudio {
    VesAudio::get(&path.replace("\"", ""))
}
