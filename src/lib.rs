use std::sync::Arc;
use wgpu::util::DeviceExt;

mod error;
mod surface;
mod window;
#[derive(Debug)]

pub struct Position {
    pub x: f32,
    pub y: f32,
    /*anchor,*/
}
#[derive(Debug)]

pub struct Scale {
    pub w: usize,
    pub h: usize,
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
