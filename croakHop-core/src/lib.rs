pub mod frog;
pub mod instruction;
pub mod interpreter;
pub mod parser;
pub mod pond;

pub use crate::frog::Frog;
pub use crate::instruction::Instruction;
pub use crate::pond::Pond;

pub enum ExecutionState {
    Running,
    Halted,
    Error(String),
    StepLimitReached,
}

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

pub fn hop(f: &mut Frog, p: &Pond) -> () {
    f.x += f.dx;
    if (f.x >= p.col as isize) {
        f.x = p.col as isize - 1;
        f.dx = -f.dx;
    } else if (f.x < 0) {
        f.x = 0;
        f.dx = -f.dx;
    }
    f.y += f.dy;
    if (f.y >= p.row as isize) {
        f.y = p.row as isize - 1;
        f.dy = -f.dy;
    } else if (f.y < 0) {
        f.y = 0;
        f.dy = -f.dy;
    }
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
