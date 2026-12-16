use std::path::PathBuf;

pub fn app_dir() -> PathBuf {
    std::env::current_dir().unwrap()
}

pub fn config_path() -> PathBuf {
    app_dir().join("config.json")
}

pub fn icons_dir() -> PathBuf {
    app_dir().join("icons")
}
