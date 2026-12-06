pub mod frog;
pub mod instruction;
pub mod interpreter;
pub mod parser;
pub mod pond;

pub use crate::frog::Frog;
pub use crate::instruction::Instruction;
pub use crate::pond::Pond;
pub use interpreter::Interpreter;
pub use parser::parse_input;

#[derive(Clone, Debug)]
pub struct ExecutionSnapshot {
    pub step: usize,
    pub x: isize,
    pub y: isize,

    pub dx: isize,
    pub dy: isize,

    pub stack: Vec<i64>,
    pub output: Vec<String>,
    pub instruction: Instruction,
}

pub fn parse_str_vec(inp: &str) -> Vec<char> {
    let mut out: Vec<char> = vec![];
    for i in inp.chars() {
        out.push(i);
    }
    out
}

pub fn to_idx(f: &Frog, p: &Pond) -> usize {
    f.y as usize * p.col + f.x as usize
}

fn bounce(mut pos: isize, mut vel: isize, len: isize) -> (isize, isize) {
    if len <= 0 {
        return (0, vel);
    }
    if len == 1 {
        return (0, if vel == 0 { 0 } else { -vel });
    }
    let max = len - 1;
    while true {
        if pos < 0 {
            pos = -pos;
            vel = -vel;
        } else if pos > max {
            pos = 2 * max - pos;
            vel = -vel;
        } else {
            break;
        }
    }
    (pos, vel)
}

pub fn hop(f: &mut Frog, p: &Pond) -> () {
    f.x += f.dx;
    f.y += f.dy;
    let (nx, ndx) = bounce(f.x, f.dx, p.col as isize);
    let (ny, ndy) = bounce(f.y, f.dy, p.row as isize);
    f.x = nx;
    f.y = ny;
    f.dx = ndx;
    f.dy = ndy;
}

pub fn to_outpt(f: &Frog, p: &Pond) -> () {
    for i in 0..p.row {
        for j in 0..p.col {
            if (f.x == j as isize && f.y == i as isize) {
                print!("o")
            } else {
                print!("{}", Instruction::to_char(p.p_grid[i * p.col + j]));
            }
        }
        println!();
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(1, 1);
    }
}
