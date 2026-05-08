use std::fmt::Display;

use crate::{error::WindowError, window::Window};

#[derive(Debug)]
pub enum Event {
    CloseRequested,
    Resize { w: u32, h: u32 },
    CursorMoved { x: f32, y: f32 },
    MousePressed { button: u8 },
    MouseReleased { button: u8 },
    KeyPressed { key: String },
    KeyReleased { key: String },
    RedrawRequested,
}
impl Event {
    pub(crate) fn from_winit(event: &winit::event::WindowEvent) -> Option<Event> {
        match event {
            winit::event::WindowEvent::CloseRequested => Some(Event::CloseRequested),
            winit::event::WindowEvent::RedrawRequested => Some(Event::RedrawRequested),

            winit::event::WindowEvent::Resized(size) => Some(Event::Resize {
                w: size.width,
                h: size.height,
            }),

            winit::event::WindowEvent::CursorMoved { position, .. } => Some(Event::CursorMoved {
                x: position.x as f32,
                y: position.y as f32,
            }),

            winit::event::WindowEvent::KeyboardInput { event, .. } => {
                let key = match &event.logical_key {
                    winit::keyboard::Key::Character(ch) => ch.to_string(),
                    other => format!("{:?}", other),
                };

                match event.state {
                    winit::event::ElementState::Pressed => Some(Event::KeyPressed { key }),

                    winit::event::ElementState::Released => Some(Event::KeyReleased { key }),
                }
            }
            _ => None,
        }
    }
}
pub struct Runner {
    window: Window,
    update: Option<Box<dyn FnMut(&[Event])>>,
    events: Vec<Event>,
}
impl Runner {
    pub fn new() -> Self {
        Self {
            window: Window::dummy(),
            update: None,
            events: vec![],
        }
    }
    pub fn with_window(mut self, window: Window) -> Self {
        self.window = window;
        self
    }
    pub fn on_loop<F>(mut self, f: F) -> Self
    where
        F: FnMut(&[Event]) + 'static,
    {
        self.update = Some(Box::new(f));
        self
    }
    pub fn run(mut self) -> Result<(), WindowError> {
        let mut events = self.events;
        let mut update = self.update;

        self.window.run_handler(move |event| {
            if let Some(e) = Event::from_winit(&event) {
                events.push(e);
            }

            match event {
                winit::event::WindowEvent::RedrawRequested => {
                    if let Some(update) = &mut update {
                        update(&events);
                    }

                    events.clear();
                }

                _ => {}
            }
        })
    }
}
