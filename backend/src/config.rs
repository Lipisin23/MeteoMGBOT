use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

fn resolve_config_path() -> PathBuf {
    let candidates = ["config.json", "backend/config.json"];
    for c in candidates {
        let p = Path::new(c);
        if p.exists() {
            return p.to_path_buf();
        }
    }
    if Path::new("backend").is_dir() {
        PathBuf::from("backend/config.json")
    } else {
        PathBuf::from("config.json")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub station_token: String,
    pub station_name: String,
    pub cloud_host: String,
    pub publish_interval_sec: u64,
    pub auto_publish: bool,
    pub city_name: String,
    pub city_lat: f64,
    pub city_lon: f64,
    pub rp5_url: String,
    pub gismeteo_url: String,
    pub yandex_url: String,
    pub host: String,
    pub port: u16,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            station_token: "YOUR_STATION_TOKEN".to_string(),
            station_name: "My Weather Station".to_string(),
            cloud_host: "https://panel.iotik.ru".to_string(),
            publish_interval_sec: 660,
            auto_publish: true,
            city_name: "Ваш город".to_string(),
            city_lat: 55.7558,
            city_lon: 37.6176,
            rp5_url: "https://rp5.ru/".to_string(),
            gismeteo_url: "https://www.gismeteo.ru/".to_string(),
            yandex_url: "https://yandex.ru/pogoda/".to_string(),
            host: "127.0.0.1".to_string(),
            port: 5000,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ConfigPatch {
    pub station_token: Option<String>,
    pub station_name: Option<String>,
    pub cloud_host: Option<String>,
    pub publish_interval_sec: Option<u64>,
    pub auto_publish: Option<bool>,
    pub city_name: Option<String>,
    pub city_lat: Option<f64>,
    pub city_lon: Option<f64>,
    pub rp5_url: Option<String>,
    pub gismeteo_url: Option<String>,
    pub yandex_url: Option<String>,
}

impl AppConfig {
    pub fn apply_patch(&mut self, patch: ConfigPatch) {
        if let Some(v) = patch.station_token { self.station_token = v; }
        if let Some(v) = patch.station_name { self.station_name = v; }
        if let Some(v) = patch.cloud_host { self.cloud_host = v; }
        if let Some(v) = patch.publish_interval_sec { self.publish_interval_sec = v.max(60); }
        if let Some(v) = patch.auto_publish { self.auto_publish = v; }
        if let Some(v) = patch.city_name { self.city_name = v; }
        if let Some(v) = patch.city_lat { self.city_lat = v; }
        if let Some(v) = patch.city_lon { self.city_lon = v; }
        if let Some(v) = patch.rp5_url { self.rp5_url = v; }
        if let Some(v) = patch.gismeteo_url { self.gismeteo_url = v; }
        if let Some(v) = patch.yandex_url { self.yandex_url = v; }
    }
}

pub fn load_config() -> AppConfig {
    let path = resolve_config_path();
    if !path.exists() {
        let cfg = AppConfig::default();
        let _ = save_config(&cfg);
        return cfg;
    }

    match fs::read_to_string(&path) {
        Ok(content) => serde_json::from_str::<AppConfig>(&content).unwrap_or_else(|e| {
            eprintln!("Ошибка парсинга {}: {e}, используются значения по умолчанию", path.display());
            AppConfig::default()
        }),
        Err(e) => {
            eprintln!("Ошибка чтения {}: {e}, используются значения по умолчанию", path.display());
            AppConfig::default()
        }
    }
}

pub fn save_config(cfg: &AppConfig) -> bool {
    let path = resolve_config_path();
    match serde_json::to_string_pretty(cfg) {
        Ok(json) => match fs::write(&path, json) {
            Ok(_) => true,
            Err(e) => {
                eprintln!("Ошибка записи {}: {e}", path.display());
                false
            }
        },
        Err(e) => {
            eprintln!("Ошибка сериализации config.json: {e}");
            false
        }
    }
}
