use crate::keyboard::Key;
#[derive(Debug)]
pub enum Event {
    /// The user requested to close the window (e.g. clicked the X button).
    CloseRequested,
    /// The window was resized to a new size.
    Resize { w: u32, h: u32 },
    /// The cursor moved to a new position within the window.
    CursorMoved { x: f32, y: f32 },
    /// A mouse button was pressed.
    MousePressed { button: u8 },
    /// A mouse button was released.
    MouseReleased { button: u8 },
    /// A keyboard key was pressed.
    KeyPressed { key: Key },
    /// A keyboard key was released.
    KeyReleased { key: Key },
    /// The window requested a redraw.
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
                    winit::keyboard::Key::Character(ch) => {
                        Key::Character(ch.to_string().chars().next()?)
                    }
                    winit::keyboard::Key::Named(named) => Key::from_winit(&named)?,
                    _ => return None,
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
