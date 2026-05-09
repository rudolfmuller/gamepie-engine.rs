use crate::{error::WindowError, event::Event, frame_state::FrameState, window::Window};

pub struct Runner {
    window: Window,
    update: Option<Box<dyn FnMut(&FrameState)>>,
    max_fps: f32,
    events: Vec<Event>,
}
impl Runner {
    pub fn new() -> Self {
        Self {
            window: Window::default(),
            update: None,
            max_fps: 30.0,
            events: vec![],
        }
    }
    pub fn with_window(mut self, window: Window) -> Self {
        self.window = window;
        self
    }
    pub fn with_fps_limit(mut self, limit: f32) -> Self {
        self.max_fps = limit;
        self
    }

    pub fn on_loop<F>(mut self, f: F) -> Self
    where
        F: FnMut(&FrameState) + 'static,
    {
        self.update = Some(Box::new(f));
        self
    }
    pub fn run(mut self) -> Result<(), WindowError> {
        let mut events = self.events;
        let mut update = self.update;
        let mut last_frame = std::time::Instant::now();
        let frame_time = std::time::Duration::from_secs_f32(1.0 / self.max_fps);

        self.window.run_handler(move |event| {
            if let Some(e) = Event::from_winit(&event) {
                events.push(e);
            }

            match event {
                winit::event::WindowEvent::RedrawRequested => {
                    let now = std::time::Instant::now();
                    let dt = now.duration_since(last_frame).as_secs_f32();
                    last_frame = now;
                    if let Some(update) = &mut update {
                        update(&FrameState {
                            events: &events,
                            dt,
                        });
                    }
                    events.clear();

                    let elapsed = last_frame.elapsed();
                    if elapsed < frame_time {
                        std::thread::sleep(frame_time - elapsed);
                    }
                }

                _ => {}
            }
        })
    }
}
