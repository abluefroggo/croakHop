use crate::*;
pub use pond::Pond;

pub fn parse_input(inp: &str) -> Result<Pond, String> {
    let lines: Vec<&str> = inp.lines().filter(|l| !l.trim().is_empty()).collect();
    let r: usize = lines.len();
    let c: usize = lines.first().map_or(0, |l| l.chars().count());
    let mut sx = 0;
    let mut sy = 0;
    let mut ln = 0;
    let mut cn;
    let mut start_count = 0;
    let mut out: Vec<Instruction> = vec![];
    for l in lines {
        cn = 0;
        for ch in l.chars() {
            let i = Instruction::from_char(ch);
            if i == None {
                return Err(format!(
                    "Invalid input ( ˶°ㅁ°) !! at row: {} col: {}",
                    ln + 1,
                    cn + 1
                ));
            }
            out.push(i.unwrap());
            if (ch == 'o') {
                start_count += 1;
                sx = cn % c;
                sy = ln % r;
            }
            cn += 1;
            if cn > c {
                return Err("Row lengths dont match up.".to_string());
            }
        }
        if cn != c {
            return Err("Row lengths dont match up".to_string());
        }
        ln += 1;
    }
    if r == 0 || c == 0 {
        return Err("Empty pond :c".to_string());
    }
    if start_count > 1 {
        return Err("Too many starting tiles.".to_string());
    }
    Ok(Pond {
        p_grid: out,
        row: r,
        col: c,
        sx: sx,
        sy: sy,
    })
}
