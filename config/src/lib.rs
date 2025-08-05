use serde::Deserialize;
use std::collections::HashMap;
use std::fs;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub server_port: u16,
    pub default_stream: String,
    pub log_level: Option<String>,
    pub bitrate_profiles: Option<Vec<BitrateProfile>>,
    pub custom: Option<HashMap<String, toml::Value>>,
}

#[derive(Debug, Deserialize)]
pub struct BitrateProfile {
    pub name: String,
    pub min_bandwidth: u32,
    pub resolution: Option<String>,
}

pub fn load_config(path: &str) -> Result<AppConfig, String> {
    let data = fs::read_to_string(path)
        .map_err(|e| format!("Gagal baca file config: {}", e))?;
    toml::from_str::<AppConfig>(&data)
        .map_err(|e| format!("Gagal parse TOML: {}", e))
}
