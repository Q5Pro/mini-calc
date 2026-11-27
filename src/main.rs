// Made in discord.gg/codeshare · astra-dev.com.tr
mod parser;

use parser::Calc;
use std::io::{self, BufRead, Write};

fn main() {
    let mut calc = Calc::new();
    let stdin = io::stdin();
    println!("mini-calc — type 'quit' to exit");
    loop {
        print!("> ");
        io::stdout().flush().ok();
        let mut line = String::new();
        if stdin.lock().read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "quit" || line == "exit" {
            break;
        }
        match calc.eval_line(line) {
            Ok(Some(v)) => println!("= {}", fmt(v)),
            Ok(None) => {}
            Err(e) => println!("error: {e}"),
        }
    }
}

fn fmt(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}
