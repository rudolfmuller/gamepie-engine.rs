pub mod error;
pub mod event;
pub mod frame_state;
pub mod keyboard;
pub mod runner;
pub mod surface;
pub mod window;
#[derive(Debug, Clone)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    /*anchor,*/
}
#[derive(Debug, Clone)]
pub struct Scale {
    pub w: u32,
    pub h: u32,
}

pub struct Render {
    // Ehhhhh, idk
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position() {
        let pos = Position { x: 3.0, y: 6.0 };
        assert_eq!(pos.x, 3.0);
        assert_eq!(pos.y, 6.0);
    }
    fn scale() {
        let scale = Scale { w: 3, h: 6 };
        assert_eq!(scale.w, 3);
        assert_eq!(scale.h, 6);
    }
}
