use chrono::Local;
use std::{fmt::Pointer, fs::File, io::Write, path::PathBuf, time::Instant};

pub struct Logger {
    log_file: File,
}

impl Logger {
    pub fn new(path: &PathBuf) -> Self {
        let file = File::options()
            .append(true)
            .create(true)
            .open(path)
            .expect(&format!("failed to open log file at {}", path.display()));
        Self { log_file: file }
    }

    pub fn info(&mut self, info: String) {
        let datetime = Local::now();
        writeln!(&self.log_file, "{} [INFO] {}", datetime, info).unwrap();
        &self.log_file.flush().unwrap();
    }

    pub fn error(&mut self, error: String) {
        let datetime = Local::now();
        writeln!(&self.log_file, "{} [ERROR] {}", datetime, error).unwrap();
        &self.log_file.flush().unwrap();
    }
}
