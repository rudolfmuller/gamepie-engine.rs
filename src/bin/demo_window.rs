use gamepie_engine::{frame_state::FrameState, runner::Runner, window::Window, Scale};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let window = Window::new()
        .with_title("gamepie_engine")
        .with_size(Scale { w: 800, h: 600 });
    let runner = Runner::new()
        .with_window(window)
        .with_fps_limit(5.0)
        .on_loop(update);
    runner.run()?;

    Ok(())
}

fn update(state: &FrameState) {
    println!("{:?}", state);
}
