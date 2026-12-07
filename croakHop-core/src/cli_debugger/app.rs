use croakhop_core::*;

use super::commands::*;
use super::render::*;

pub struct Debugger {
    pub interpreter: Interpreter,
    pub running: bool,
}

impl Debugger {
    pub fn new(interpreter: Interpreter) -> Self {
        Self {
            interpreter,
            running: true,
        }
    }
    pub fn start(&mut self) {
        while self.running {
            render(&self.interpreter);
            let command = get_command();

            self.running = execute(command, &mut self.interpreter);
        }
        clear();
        println!("Debugger Terminated.");
    }
}
