use crate::*;

pub struct Frog {
    pub x: isize,
    pub y: isize,
    pub dx: isize,
    pub dy: isize,
    pub lp_stack: Vec<i64>,
}

impl Frog {
    pub fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            dx: 1,
            dy: 0,
            lp_stack: vec![],
        }
    }
    pub fn new_at(x: isize, y: isize) -> Self {
        Self {
            x: x,
            y: y,
            dx: 1,
            dy: 0,
            lp_stack: vec![],
        }
    }
}
