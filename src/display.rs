use crate::utils;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[derive(Clone)]
pub struct DisplayManager {
    icon: Arc<Mutex<Icon>>,
}

impl DisplayManager {
    pub fn new() -> Self {
        let icon = Self::load_icon("0").expect("icons/0.png not found");
        Self {
            icon: Arc::new(Mutex::new(icon)),
        }
    }

    fn load_icon(name: &str) -> Result<Icon, String> {
        let path = utils::icons_dir().join(format!("{name}.png"));
        let img = image::open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .into_rgba8();
        let (w, h) = img.dimensions();
        Icon::from_rgba(img.into_raw(), w, h).map_err(|e| e.to_string())
    }

    pub fn set_icon(&self, name: &str) -> Result<(), String> {
        let new_icon = Self::load_icon(name)?;
        *self.icon.lock().unwrap() = new_icon;
        Ok(())
    }

    pub fn run(&self) -> Result<(), String> {
        let event_loop = EventLoopBuilder::new().build();

        let menu = Menu::new();
        let quit = MenuItem::new("Quit", true, None);
        menu.append(&quit).unwrap();
        let quit_id = quit.id().clone();

        let mut tray: Option<TrayIcon> = None;
        let icon_shared = self.icon.clone();

        event_loop.run(move |event, _, flow| {
            *flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(100));

            if let Event::NewEvents(StartCause::Init) = event {
                let icon = icon_shared.lock().unwrap().clone();
                tray = Some(
                    TrayIconBuilder::new()
                        .with_menu(Box::new(menu.clone()))
                        .with_tooltip("Tray icon")
                        .with_icon(icon)
                        .build()
                        .unwrap(),
                );
            }

            if let Some(t) = &tray {
                let icon = icon_shared.lock().unwrap().clone();
                t.set_icon(Some(icon)).ok();
            }

            if let Ok(ev) = MenuEvent::receiver().try_recv() {
                if ev.id == quit_id {
                    tray.take();
                    *flow = ControlFlow::Exit;
                }
            }
        });

        Ok(())
    }
}
