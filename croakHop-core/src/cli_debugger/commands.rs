use croakhop_core::*;
use std::io::{self, Write};

pub enum DebuggerCommand {
    Step,
    Run,
    Undo,
    Quit,
    Invalid,
}

pub fn get_command() -> DebuggerCommand {
    print!("\n> ");
    io::stdout().flush().unwrap();
    let mut input = String::new();

    io::stdin().read_line(&mut input).expect("Failed reading");

    match input.trim() {
        "s" | "step" => DebuggerCommand::Step,
        "r" | "run" => DebuggerCommand::Run,
        "u" | "undo" => DebuggerCommand::Undo,
        "q" | "quit" => DebuggerCommand::Quit,
        _ => DebuggerCommand::Invalid,
    }
}

pub fn execute(command: DebuggerCommand, interpreter: &mut Interpreter) -> bool {
    match command {
        DebuggerCommand::Step => {
            interpreter.step();
        }
        DebuggerCommand::Run => {
            interpreter.run(1000, false);
        }
        DebuggerCommand::Undo => {
            interpreter.undo();
        }
        DebuggerCommand::Quit => {
            return false;
        }
        DebuggerCommand::Invalid => {
            println!("unknown command");
        }
    }
    true
}
