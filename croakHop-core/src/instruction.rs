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
    Flipper,
}

impl Instruction {
    pub fn from_char(ctile: char) -> Option<Instruction> {
        if ctile.is_ascii_digit() {
            Some(Instruction::Push(ctile as i64 - 48))
        } else {
            match ctile {
                '.' => Some(Instruction::Empty),
                '@' => Some(Instruction::Turn),
                '^' => Some(Instruction::Up),
                'v' => Some(Instruction::Down),
                '<' => Some(Instruction::Left),
                '>' => Some(Instruction::Right),
                'c' => Some(Instruction::Accelerate),
                ':' => Some(Instruction::Duplicate),
                's' => Some(Instruction::Swap),
                'x' => Some(Instruction::Pop),
                '+' => Some(Instruction::Add),
                '-' => Some(Instruction::Subtract),
                '*' => Some(Instruction::Multiply),
                '/' => Some(Instruction::Divide),
                '%' => Some(Instruction::Modulo),
                'p' => Some(Instruction::OutputNum),
                'a' => Some(Instruction::OutputASCII),
                '#' => Some(Instruction::Halt),
                'o' => Some(Instruction::Empty),
                'f' => Some(Instruction::Flipper),
                _ => None,
            }
        }
    }
    pub fn to_char(ctile: Instruction) -> char {
        match ctile {
            Instruction::Flipper => 'f',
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
