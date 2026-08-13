// asm86 — 标准 8086 (MASM/TASM 风格) 汇编教学模拟器。

mod ast;
mod interp;
mod lexer;
mod parser;
mod token;

use std::env;
use std::io::Write;

use ast::Stmt;
use interp::Cpu;
use lexer::lexical_analysis;
use parser::parse_program;

fn main() {
    println!("asm86 0.1 — standard 8086 (MASM/TASM) teaching simulator");
    println!("  run <file>       run an .asm file");
    println!("  v                view registers & flags");
    println!("  r                reset cpu");
    println!("  <instruction>    execute a single instruction line (no labels/jumps)");
    println!("  exit / quit      quit");
    println!();

    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        run_file(&args[1]);
    }

    repl();
}

fn run_file(file_name: &str) -> i32 {
    let mut name = file_name.to_string();
    if !std::path::Path::new(&name).exists()
        && std::path::Path::new(&name).extension().is_none()
    {
        name.push_str(".asm");
    }
    if !std::path::Path::new(&name).exists() {
        println!("  error: file not found: {}", name);
        return -1;
    }
    let src = match std::fs::read_to_string(&name) {
        Ok(s) => s,
        Err(_) => {
            println!("  error: cannot read file.");
            return -1;
        }
    };

    let tokens = match lexical_analysis(&src) {
        Ok(t) => t,
        Err(e) => {
            println!("{}", e.msg);
            return -2;
        }
    };
    let prog = match parse_program(&tokens) {
        Ok(p) => p,
        Err(e) => {
            println!("{}", e.msg);
            return -3;
        }
    };

    let mut cpu = Cpu::new();
    match cpu.run(&prog) {
        Ok(_) => {
            if !cpu.halted {
                println!();
            }
            0
        }
        Err(e) => {
            println!("{}", e.msg);
            -4
        }
    }
}

fn repl() {
    let mut cpu = Cpu::new();

    loop {
        print!("> ");
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        let cmd = line.trim().to_string();
        if cmd.is_empty() {
            continue;
        }
        if cmd.eq_ignore_ascii_case("exit") || cmd.eq_ignore_ascii_case("quit") {
            break;
        }
        if cmd.eq_ignore_ascii_case("v") {
            cpu.print_registers();
            continue;
        }
        if cmd.eq_ignore_ascii_case("r") {
            cpu.reset();
            println!("  cpu reset.");
            continue;
        }
        if let Some(rest) = cmd.strip_prefix("run ") {
            run_file(rest.trim());
            cpu.reset();
            continue;
        }

        // 作为单条指令解析执行
        let tokens = match lexical_analysis(&cmd) {
            Ok(t) => t,
            Err(e) => {
                println!("{}", e.msg);
                continue;
            }
        };
        let prog = match parse_program(&tokens) {
            Ok(p) => p,
            Err(e) => {
                println!("{}", e.msg);
                continue;
            }
        };
        if prog.stmts.is_empty() {
            continue;
        }
        match &prog.stmts[0] {
            Stmt::Instr { mnem, op1, op2, line } => {
                if let Err(e) = cpu.exec_one(mnem, op1, op2, *line) {
                    println!("{}", e.msg);
                }
            }
            Stmt::Label(_) => {
                println!("  error: labels not supported in REPL.");
            }
        }
    }
}
