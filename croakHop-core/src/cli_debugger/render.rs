use croakhop_core::*;

pub fn clear() {
    print!("\x1B[2J\x1B[H");
}

pub fn render(interpreter: &Interpreter) {
    clear();
    println!("===========================================================================");
    println!("CROAKHOP DEBUGGER");
    println!("===========================================================================");
    draw_pond(interpreter);
    println!("===========================================================================");
    draw_frog(interpreter);
    draw_stack(interpreter);
    draw_output(interpreter);
    println!("===========================================================================");
    println!("[s]tep [r]un [u]ndo [q]uit");
    println!("===========================================================================");
}

fn draw_pond(i: &Interpreter) {
    println!(" POND");

    for y in 0..i.p.row {
        print!(" ");
        for x in 0..i.p.col {
            let idx = y * i.p.col + x;

            if i.f.x == x as isize && i.f.y == y as isize {
                print!("\x1B[32mo\x1B[0m ");
            } else {
                print!("{} ", Instruction::to_char(i.p.p_grid[idx]));
            }
        }
        println!();
    }
}

fn draw_frog(i: &Interpreter) {
    println!("\n FROG");
    println!(" Pos: ({}, {})", i.f.x, i.f.y);
    println!(" Vel: ({}, {})", i.f.dx, i.f.dy);
    println!(" Steps: {}", i.steps);
}

fn draw_stack(i: &Interpreter) {
    println!("\n STACK");
    println!(" {:?}", i.f.lp_stack);
}

fn draw_output(i: &Interpreter) {
    println!("\n OUTPUT");
    for item in &i.out {
        print!("{}", item);
    }
    println!();
}
