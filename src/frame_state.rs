use crate::runner::Event;
/// The structure that holds the data for the current frame
#[derive(Debug)]
pub struct FrameState<'a> {
    /// Event queue
    pub events: &'a Vec<Event>,
    /// Delta time
    pub dt: f32,
}
