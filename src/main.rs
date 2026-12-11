mod clipboard;
mod display;
mod solver;
mod utils;

const MAX_SIZE: u32 = 1568;
const QUALITY: u8 = 85;

use base64::{Engine, engine::general_purpose::STANDARD};
use clipboard_master::Master;
use image::{
    DynamicImage, RgbaImage,
    codecs::jpeg::JpegEncoder,
    imageops::{FilterType, resize},
};
use std::{sync::mpsc, thread};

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

fn main() {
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
}
// fn main() {
//     let display_manager = display::DisplayManager::new();
//     let dm = display_manager.clone();
//     std::thread::spawn(move || {
//         std::thread::sleep(std::time::Duration::from_millis(500));
//         dm.set_icon("2").unwrap();
//         std::thread::sleep(std::time::Duration::from_secs(3));
//         let mut i = 0;
//         loop {
//             dm.set_icon(&format!("{}", i % 5)).unwrap();
//             std::thread::sleep(std::time::Duration::from_secs(1));
//             i += 1;
//         }
//     });
//
//     display_manager.run().unwrap();
// }
