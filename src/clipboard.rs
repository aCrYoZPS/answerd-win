use arboard::{Clipboard, Error as ClipErr};
use clipboard_master::{CallbackResult, ClipboardHandler};
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    io,
    sync::mpsc::Sender,
    thread,
    time::Duration,
};

pub struct RawImage {
    pub bytes: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub struct Capture {
    pub text: Option<String>,
    pub image: Option<RawImage>,
}

fn read_retry<T>(mut f: impl FnMut(&mut Clipboard) -> Result<T, ClipErr>) -> Option<T> {
    for _ in 0..10 {
        if let Ok(mut c) = Clipboard::new() {
            match f(&mut c) {
                Ok(v) => return Some(v),
                Err(ClipErr::ClipboardOccupied) => {}
                Err(_) => return None,
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    None
}

pub struct Handler {
    pub tx: Sender<Capture>,
    pub last_hash: u64,
}

impl ClipboardHandler for Handler {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        let text = read_retry(|c| c.get_text())
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty());

        let image = read_retry(|c| c.get_image()).map(|i| RawImage {
            width: i.width as u32,
            height: i.height as u32,
            bytes: i.bytes.into_owned(),
        });

        if text.is_none() && image.is_none() {
            return CallbackResult::Next;
        }

        let mut h = DefaultHasher::new();
        text.hash(&mut h);
        if let Some(i) = &image {
            (i.width, i.height).hash(&mut h);
            i.bytes.hash(&mut h);
        }
        let hash = h.finish();
        if hash == self.last_hash {
            return CallbackResult::Next;
        }
        self.last_hash = hash;

        let _ = self.tx.send(Capture { text, image });
        CallbackResult::Next
    }

    fn on_clipboard_error(&mut self, e: io::Error) -> CallbackResult {
        eprintln!("clipboard error: {e}");
        CallbackResult::Next
    }
}
