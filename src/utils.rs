use std::path::PathBuf;

pub fn app_dir() -> PathBuf {
    std::env::current_dir().unwrap()
}

pub fn icons_dir() -> PathBuf {
    app_dir().join("icons")
}
