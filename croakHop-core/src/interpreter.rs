use crate::instruction::Instruction;
use crate::*;

pub const ACCELERATION_FACTOR: isize = 2;

#[derive(Eq, PartialEq)]
pub enum StepResult {
    Continue,
    Halted,
    Error(String),
}

#[derive(Eq, PartialEq)]
pub enum ExecutionState {
    Running,
    Halted,
    Error(String),
    StepLimitReached,
}

pub struct Interpreter {
    pub p: Pond,
    pub f: Frog,
    pub out: Vec<String>,
    pub steps: usize,
    pub state: ExecutionState,
    pub history: Vec<ExecutionSnapshot>,
}

impl Interpreter {
    pub fn new(p: Pond) -> Self {
        let nf: Frog = Frog {
            x: p.sx as isize,
            y: p.sy as isize,
            dx: 1,
            dy: 0,
            lp_stack: vec![],
        };
        let mut interpreter = Self {
            p: p,
            f: nf,
            out: vec![],
            steps: 0,
            state: ExecutionState::Running,
            history: vec![],
        };
        interpreter.save_snapshot(Instruction::Empty);
        interpreter
    }

    pub fn save_snapshot(&mut self, ins: Instruction) {
        let snapshot = ExecutionSnapshot {
            step: self.steps,
            x: self.f.x,
            y: self.f.y,
            dx: self.f.dx,
            dy: self.f.dy,
            stack: self.f.lp_stack.clone(),
            output: self.out.clone(),
            instruction: ins,
        };
        self.history.push(snapshot);
    }

    pub fn step(&mut self) -> StepResult {
        self.steps += 1;
        hop(&mut self.f, &self.p);
        let idx = to_idx(&self.f, &self.p);
        let ctile: Instruction = self.p.p_grid[idx];
        match ctile {
            Instruction::Empty => {}
            Instruction::Turn => {
                let old_dx = self.f.dx;
                self.f.dx = -self.f.dy;
                self.f.dy = old_dx;
            }
            Instruction::Up => {
                self.f.dx = 0;
                self.f.dy = -self.f.dy.abs();
                if self.f.dy == 0 {
                    self.f.dy = -1;
                }
            }
            Instruction::Down => {
                self.f.dx = 0;
                self.f.dy = self.f.dy.abs();
                if self.f.dy == 0 {
                    self.f.dy = 1;
                }
            }
            Instruction::Left => {
                self.f.dx = -self.f.dx.abs();
                self.f.dy = 0;
                if self.f.dx == 0 {
                    self.f.dx = -1
                }
            }
            Instruction::Right => {
                self.f.dx = self.f.dx.abs();
                self.f.dy = 0;
                if self.f.dx == 0 {
                    self.f.dx = 1;
                }
            }
            Instruction::Accelerate => {
                self.f.dx *= ACCELERATION_FACTOR;
                self.f.dy *= ACCELERATION_FACTOR;
            }
            Instruction::Duplicate => {
                let t = self.f.lp_stack.last().copied().unwrap_or(0);
                self.f.lp_stack.push(t);
            }
            Instruction::Push(n) => {
                self.f.lp_stack.push(n);
            }
            Instruction::Swap => {
                if self.f.lp_stack.len() > 1 {
                    let idxa = self.f.lp_stack.len() - 1;
                    let idxb = idxa - 1;
                    let temp = self.f.lp_stack[idxb];
                    self.f.lp_stack[idxb] = self.f.lp_stack[idxa];
                    self.f.lp_stack[idxa] = temp;
                }
            }
            Instruction::Pop => {
                self.f.lp_stack.pop();
            }
            Instruction::Add => {
                let a = self.f.lp_stack.pop().unwrap_or(0);
                let b = self.f.lp_stack.pop().unwrap_or(0);
                self.f.lp_stack.push(a + b);
            }
            Instruction::Multiply => {
                let a = self.f.lp_stack.pop().unwrap_or(0);
                let b = self.f.lp_stack.pop().unwrap_or(0);
                self.f.lp_stack.push(a * b);
            }
            Instruction::Subtract => {
                let a = self.f.lp_stack.pop().unwrap_or(0);
                let b = self.f.lp_stack.pop().unwrap_or(0);
                self.f.lp_stack.push(b - a);
            }
            Instruction::Divide => {
                let a = self.f.lp_stack.pop().unwrap_or(0);
                let b = self.f.lp_stack.pop().unwrap_or(0);
                if a == 0 {
                    self.f.lp_stack.push(b);
                } else {
                    self.f.lp_stack.push(b / a);
                }
            }
            Instruction::Modulo => {
                let a = self.f.lp_stack.pop().unwrap_or(0);
                let b = self.f.lp_stack.pop().unwrap_or(0);
                if a == 0 {
                    self.f.lp_stack.push(b);
                } else {
                    self.f.lp_stack.push(b % a);
                }
            }
            Instruction::OutputNum => {
                self.out
                    .push(self.f.lp_stack.pop().unwrap_or(0).to_string());
            }
            Instruction::OutputASCII => {
                self.out
                    .push((self.f.lp_stack.pop().unwrap_or(0) as u8 as char).to_string());
            }
            Instruction::Flipper => self.p.p_grid[idx] = Instruction::Turn,
            Instruction::Halt => {
                self.save_snapshot(ctile);
                return StepResult::Halted;
            }
        }
        self.save_snapshot(ctile);
        StepResult::Continue
    }

    pub fn undo(&mut self) -> StepResult {
        if self.history.len() <= 1 {
            return StepResult::Error("UndoBoundsError".to_string());
        }
        let snapshot: ExecutionSnapshot = self.history.pop().unwrap();
        if snapshot.instruction == Instruction::Flipper {
            let idx = snapshot.y as usize * self.p.col + snapshot.x as usize;
            self.p.p_grid[idx] = Instruction::Flipper;
        }

        if let Some(prev) = self.history.last() {
            self.steps = prev.step;
            self.f.x = prev.x;
            self.f.y = prev.y;
            self.f.dx = prev.dx;
            self.f.dy = prev.dy;
            self.f.lp_stack = prev.stack.clone();
            self.out = prev.output.clone();
            self.state = ExecutionState::Running;
        }

        StepResult::Continue
    }

    pub fn run(&mut self, steps_limit: usize, verbose: bool) {
        let mut running = StepResult::Continue;
        while self.steps < steps_limit && self.state == ExecutionState::Running {
            running = self.step();
            match &running {
                StepResult::Halted => {
                    self.state = ExecutionState::Halted;
                    break;
                }
                StepResult::Error(e) => {
                    self.state = ExecutionState::Error(format!("Step Error: {}", e));
                    break;
                }
                StepResult::Continue => {}
            }
            if verbose {
                println!(
                    "x: {} y: {} dx: {} dy: {}",
                    self.f.x, self.f.y, self.f.dx, self.f.dy
                );
                to_outpt(&self.f, &self.p);
            }
        }
        if (self.steps >= steps_limit && running == StepResult::Continue) {
            self.state = ExecutionState::StepLimitReached;
        }
        for i in &self.out {
            print!("{}", i);
        }
    }
}
