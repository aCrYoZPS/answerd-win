use std::path::PathBuf;

use serde::Deserialize;

use crate::errors::ConfigError;

#[derive(Deserialize)]
pub struct Config {
    pub llm_url: String,
    pub llm_key: String,
    pub system_prompt: String,
    pub timeout_seconds: u64,
    pub model: String,
    pub thinking: bool,
    pub web_search: bool,
    pub max_tokens: Option<u32>,
    pub temperature: Option<f32>,
}

pub fn load_config(path: PathBuf) -> Result<Config, ConfigError> {
    let config_json = std::fs::read_to_string(path)?;
    let config = serde_json::from_str(&config_json)?;
    return Ok(config);
}
