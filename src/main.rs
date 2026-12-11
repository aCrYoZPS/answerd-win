mod clipboard;
mod display;
mod solver;
mod utils;

const MAX_SIZE: u32 = 1568;
const QUALITY: u8 = 85;

use base64::{engine::general_purpose::STANDARD, Engine};
use clipboard_master::Master;
use dotenvy;
use image::{
    codecs::jpeg::JpegEncoder,
    imageops::{resize, FilterType},
    DynamicImage, RgbaImage,
};
use std::{env, sync::mpsc, thread};

fn compress(rgba: Vec<u8>, w: u32, h: u32, max_side: u32, quality: u8) -> Option<String> {
    let img = RgbaImage::from_raw(w, h, rgba)?;
    let img = if w.max(h) > max_side {
        let k = max_side as f32 / w.max(h) as f32;
        resize(
            &img,
            (w as f32 * k) as u32,
            (h as f32 * k) as u32,
            FilterType::Triangle,
        )
    } else {
        img
    };
    let rgb = DynamicImage::ImageRgba8(img).to_rgb8();
    let mut buf = Vec::new();
    JpegEncoder::new_with_quality(&mut buf, quality)
        .encode_image(&rgb)
        .ok()?;
    Some(format!("data:image/jpeg;base64,{}", STANDARD.encode(buf)))
}

#[tokio::main]
fn main() -> Result<(), String> {
    dotenvy::dotenv().ok();
    let key = env::var("LLM_API_KEY").map_err(|err| format!("API key not found: {err}"))?;
    let llm_url = env::var("LLM_BASE_URL").map_err(|err| format!("LLM URL not found: {err}"))?;

    let (tx_clipboard, rx_clipboard) = mpsc::channel::<clipboard::Capture>();
    let (tx_display, rx_display) = mpsc::channel::<String>();
    let display_manager = display::DisplayManager::new();
    let display_manager_hanlde = display_manager.clone();

    thread::spawn(move || {
        for cap in rx_clipboard {
            let image_url = cap
                .image
                .and_then(|i| compress(i.bytes, i.width, i.height, MAX_SIZE, QUALITY));

            println!(
                "capture: text={} image={}",
                cap.text.as_deref().map_or(0, str::len),
                image_url.as_deref().map_or(0, str::len),
            );
            let name = format!(
                "{}{}",
                cap.text
                    .as_deref()
                    .map_or("1".to_owned(), |_| "2".to_owned()),
                image_url
                    .as_deref()
                    .map_or("3".to_owned(), |_| "4".to_owned()),
            );

            let _ = tx_display.send(name);
            // тут запрос к модели: текст + image_url в одном сообщении
        }
    });

    thread::spawn(move || {
        for cap in rx_display {
            let _ = display_manager_hanlde.set_icon(&cap);
        }
    });
    thread::spawn(move || {
        Master::new(clipboard::Handler {
            tx: tx_clipboard,
            last_hash: 0,
        })?
        .run()
    });

    display_manager.run().unwrap();
    Ok(())
}
