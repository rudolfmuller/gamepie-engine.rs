use crate::error::WindowError;
use crate::Scale;
use winit::event::Event;

#[derive(Debug, Clone)]
pub struct WindowAttributes {
    pub title: String,
    pub scale: Scale,
    pub max_scale: Option<Scale>,
    pub min_scale: Option<Scale>,
    pub maximized: bool,
}
impl std::default::Default for WindowAttributes {
    fn default() -> Self {
        Self {
            title: "gamepie".to_string(),
            scale: Scale { w: 800, h: 600 },
            max_scale: None,
            min_scale: None,
            maximized: false,
        }
    }
}

#[derive(Debug)]
pub struct Window {
    attributes: WindowAttributes,
}
impl Window {
    pub fn new() -> Self {
        Self {
            attributes: WindowAttributes::default(),
        }
    }
    pub fn with_title(mut self, title: &str) -> Self {
        self.attributes.title = title.to_string();
        self
    }
    pub fn with_size(mut self, scale: Scale) -> Self {
        self.attributes.scale = scale;
        self
    }
    pub fn with_max_size(mut self, max: Scale) -> Self {
        self.attributes.max_scale = Some(max);
        self
    }
    pub fn with_min_size(mut self, min: Scale) -> Self {
        self.attributes.min_scale = Some(min);
        self
    }
    pub(crate) fn run_handler<F>(self, mut handler: F) -> Result<(), WindowError>
    where
        F: FnMut(winit::event::WindowEvent),
    {
        let event_loop = winit::event_loop::EventLoop::new().map_err(WindowError::EventLoop)?;
        let mut window: Option<winit::window::Window> = None;
        let attributes = self.attributes.clone();

        event_loop
            .run(move |event, elwt| match event {
                Event::WindowEvent { event, .. } => {
                    handler(event);
                }
                Event::Resumed => {
                    if window.is_none() {
                        window = Some(
                            elwt.create_window(
                                winit::window::WindowAttributes::default()
                                    .with_title(attributes.title.clone())
                                    .with_inner_size(winit::dpi::LogicalSize::new(
                                        attributes.scale.w,
                                        attributes.scale.h,
                                    ))
                                    .with_visible(true),
                            )
                            .unwrap(),
                        );
                    }
                    println!("window ready")
                }
                Event::LoopExiting => elwt.exit(),
                Event::AboutToWait => {
                    if let Some(window) = &window {
                        window.request_redraw();
                    }
                }
                _ => {}
            })
            .map_err(WindowError::EventLoop)
    }
}
impl Default for Window {
    fn default() -> Self {
        Self {
            attributes: WindowAttributes::default(),
        }
    }
}
