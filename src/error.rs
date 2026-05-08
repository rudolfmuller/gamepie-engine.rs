#[derive(thiserror::Error, Debug)]
pub enum WindowError {
    #[error("failed to create event loop")]
    EventLoop(winit::error::EventLoopError),
    #[error("missing event loop")]
    MissingEventLoop,
    #[error("os error")]
    OsError(winit::error::OsError),
}
