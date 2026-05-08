use crate::error::WindowError;
use crate::Scale;
use std::sync::Arc;
use winit::event::{Event, WindowEvent};
//use winit::platform::run_on_demand::EventLoopExtRunOnDemand;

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
    //pub title: String,
    //pub scale: Scale,
    attributes: WindowAttributes,
    window: Option<Arc<winit::window::Window>>,
    event_loop: Option<winit::event_loop::EventLoop<()>>,
}
impl Window {
    pub fn new() -> Self {
        Self {
            attributes: WindowAttributes::default(),
            window: None,
            event_loop: None,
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

    pub fn spawn(&self) -> Result<Self, WindowError> {
        let attributes = self.attributes.clone();
        let event_loop = winit::event_loop::EventLoop::new().map_err(WindowError::EventLoop)?;
        let window = Arc::new(
            event_loop
                .create_window(
                    winit::window::Window::default_attributes()
                        .with_title(attributes.title.clone())
                        .with_inner_size(winit::dpi::LogicalSize::new(
                            attributes.scale.w,
                            attributes.scale.h,
                        )),
                )
                .map_err(WindowError::OsError)?,
        );
        Ok(Self {
            attributes,
            window: Some(window),
            event_loop: Some(event_loop),
        })
    }
    pub fn run(mut self) -> Result<(), WindowError> {
        let window = self.window.clone();
        let event_loop = self
            .event_loop
            .take()
            .ok_or(WindowError::MissingEventLoop)?;

        event_loop
            .run(move |event, elwt| match event {
                Event::WindowEvent {
                    event: WindowEvent::CloseRequested,
                    ..
                } => {
                    elwt.exit();
                }

                Event::AboutToWait => {
                    if let Some(w) = &window {
                        w.request_redraw();
                    }
                }

                Event::WindowEvent {
                    event: WindowEvent::RedrawRequested,
                    ..
                } => {}
                Event::Resumed => println!("window ready"),

                _ => {}
            })
            .map_err(WindowError::EventLoop)
    }
}
