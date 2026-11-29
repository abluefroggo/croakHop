use crate::*;

#[derive(Clone, Debug, Copy, PartialEq, Eq)]
pub enum Instruction {
    Empty,
    Turn,
    Up,
    Down,
    Left,
    Right,
    Accelerate,
    Duplicate,
    Push(i64),
    Swap,
    Pop,
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    OutputNum,
    OutputASCII,
    Halt,
}

impl Instruction {
    pub fn from_char(ctile: char) -> Instruction {
        if ctile.is_ascii_digit() {
            Instruction::Push(ctile as i64 - 48)
        } else {
            match ctile {
                '.' => Instruction::Empty,
                '@' => Instruction::Turn,
                '^' => Instruction::Up,
                'v' => Instruction::Down,
                '<' => Instruction::Left,
                '>' => Instruction::Right,
                'c' => Instruction::Accelerate,
                ':' => Instruction::Duplicate,
                's' => Instruction::Swap,
                'x' => Instruction::Pop,
                '+' => Instruction::Add,
                '-' => Instruction::Subtract,
                '*' => Instruction::Multiply,
                '/' => Instruction::Divide,
                '%' => Instruction::Modulo,
                'p' => Instruction::OutputNum,
                'a' => Instruction::OutputASCII,
                '#' => Instruction::Halt,
                _ => Instruction::Empty,
            }
        }
    }
    pub fn to_char(ctile: Instruction) -> char {
        match ctile {
            Instruction::Empty => '.',
            Instruction::Turn => '@',
            Instruction::Up => '^',
            Instruction::Down => 'v',
            Instruction::Left => '<',
            Instruction::Right => '>',
            Instruction::Accelerate => 'c',
            Instruction::Duplicate => ':',
            Instruction::Swap => 's',
            Instruction::Pop => 'x',
            Instruction::Add => '+',
            Instruction::Subtract => '-',
            Instruction::Multiply => '*',
            Instruction::Divide => '/',
            Instruction::Modulo => '%',
            Instruction::OutputNum => 'p',
            Instruction::OutputASCII => 'a',
            Instruction::Halt => '#',
            Instruction::Push(n) => (n + 48) as u8 as char,
        }
    }
}
