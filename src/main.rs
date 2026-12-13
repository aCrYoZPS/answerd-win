mod bench;
mod clipboard;
mod display;
mod errors;
mod logger;
mod solver;
mod utils;

const MAX_SIZE: u32 = 1920;
const QUALITY: u8 = 60;

use crate::solver::{DEFAULT_MODEL, DEFAULT_SYSTEM_PROMPT, Solver, SolverConfig};
use base64::{Engine, engine::general_purpose::STANDARD};
use clipboard_master::Master;
use dotenvy;
use image::{
    DynamicImage, RgbaImage,
    codecs::jpeg::JpegEncoder,
    imageops::{FilterType, resize},
};
use std::{env, sync::mpsc, thread, time::Duration};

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

fn main() -> Result<(), String> {
    dotenvy::dotenv().ok();
    let key = env::var("LLM_API_KEY").map_err(|err| format!("API key not found: {err}"))?;
    let llm_url = env::var("LLM_BASE_URL").map_err(|err| format!("LLM URL not found: {err}"))?;
    let solver_cfg = SolverConfig {
        url: llm_url,
        key,
        system_prompt: DEFAULT_SYSTEM_PROMPT.to_owned(),
        timeout: Duration::from_secs(120),
        model: Some(DEFAULT_MODEL.to_owned()),
        thinking: false,
        max_tokens: None,
        web_search: false,
        temperature: None,
    };
    let solver = Solver::new(solver_cfg);

    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("bench") {
        return bench::run(&solver, &args[2..]);
    }

    let mut logger = logger::Logger::new(&utils::app_dir().join("answerd-win.log"));

    let (tx_clipboard, rx_clipboard) = mpsc::channel::<clipboard::Capture>();
    let (tx_display, rx_display) = mpsc::channel::<String>();
    let display_manager = display::DisplayManager::new();
    let display_manager_hanlde = display_manager.clone();

    thread::spawn(move || {
        for cap in rx_clipboard {
            let image_url = cap
                .image
                .and_then(|i| compress(i.bytes, i.width, i.height, MAX_SIZE, QUALITY));

            logger.info(format!(
                "capture: text={} image={}",
                cap.text.as_deref().map_or(0, str::len),
                image_url.as_deref().map_or(0, str::len),
            ));

            let mut name: String = "0".to_owned();
            if cap.text.is_some() {
                match solver.ask_text(cap.text.clone().unwrap()) {
                    Ok(res) => {
                        logger.info(format!("Answered {} with {}", cap.text.unwrap(), &res));
                        name = res;
                    }
                    Err(err) => logger.error(format!("{err}")),
                };
            } else if image_url.is_some() {
                match solver.ask_img(image_url.unwrap()) {
                    Ok(res) => {
                        logger.info(format!("Answered image with {}", &res));
                        name = res
                    }
                    Err(err) => logger.error(format!("{err}")),
                }
            }

            let _ = tx_display.send(name);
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
