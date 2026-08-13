// xvm - 类 8086 汇编教学语言解释器

mod interpreter;
mod parser;
mod sentence;
mod token;

use std::env;
use std::io::Write;

use interpreter::Interpreter;
use parser::{lexical_analysis, parsing};
use sentence::SentenceType;

fn main() {
    println!("Welcome to xvm 0.1 (Rust port)");
    println!("press \"run filename\" to execute.");
    println!("press \"v\" to view all register state.");
    println!("press \"r\" to reset all register state.\n");
    println!("press \"exit\" or \"quit\" to exit.");
    println!();

    let args: Vec<String> = env::args().collect();
    if args.len() > 1 {
        run_file(&args[1]);
    }

    actual();
}

// 运行一个文件，返回退出码（负数表示出错）。
fn run_file(file_name: &str) -> i32 {
    let mut file_name = file_name.to_string();

    // 扩展名不存在时自动补 .x
    if !std::path::Path::new(&file_name).exists()
        && std::path::Path::new(&file_name).extension().is_none()
    {
        file_name.push_str(".x");
    }

    if !std::path::Path::new(&file_name).exists() {
        println!("  error: file not found.");
        return -1;
    }

    let source_program = match std::fs::read_to_string(&file_name) {
        Ok(s) => s,
        Err(_) => {
            println!("  error: file not found.");
            return -1;
        }
    };

    let tokens = match lexical_analysis(&source_program) {
        Ok(t) => t,
        Err(e) => {
            println!("{}", e.msg);
            return -2;
        }
    };

    let sentences = match parsing(&tokens) {
        Ok(s) => s,
        Err(e) => {
            println!("{}", e.msg);
            return -3;
        }
    };

    let mut interp = Interpreter::new();
    interp.reset_registers();
    let result = interp.run(&sentences);
    if let Err(e) = result {
        println!("{}", e.msg);
        return -4;
    }

    println!();
    0
}

// 交互式终端。
fn actual() {
    let mut interp = Interpreter::new();
    interp.reset_registers();

    loop {
        print!("> ");
        let _ = std::io::stdout().flush();

        let mut cmd = String::new();
        match std::io::stdin().read_line(&mut cmd) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        let cmd = cmd.trim().to_string();

        if cmd.is_empty() {
            continue;
        }

        if cmd.eq_ignore_ascii_case("exit") || cmd.eq_ignore_ascii_case("quit") {
            break;
        }

        if cmd.to_lowercase().starts_with("run ") {
            run_file(&cmd[4..]);
            interp.reset_registers();
            continue;
        }

        if cmd.eq_ignore_ascii_case("v") {
            interp.print_registers();
            continue;
        }

        if cmd.eq_ignore_ascii_case("r") {
            interp.reset_registers();
            continue;
        }

        // 尝试作为指令解析执行
        let tokens = match lexical_analysis(&cmd) {
            Ok(t) => t,
            Err(e) => {
                println!("{}", e.msg);
                continue;
            }
        };

        let sentences = match parsing(&tokens) {
            Ok(s) => s,
            Err(e) => {
                println!("{}", e.msg);
                continue;
            }
        };

        for sentence in sentences.iter() {
            // 交互模式不支持标签、jmp、jnc
            if sentence.type_ == SentenceType::Label
                || sentence.instruct.name == "jmp"
                || sentence.instruct.name == "jnc"
            {
                println!("  error: instruct not support.");
                break;
            }

            if let Err(e) = interp.run_one(sentence, 0) {
                println!("{}", e.msg);
                break;
            }

            // int 10 输出后补一个换行
            if sentence.instruct.name == "int" && sentence.opt1.is_some() {
                if sentence.opt1.as_ref().unwrap().name == "10" {
                    println!();
                }
            }
        }
    }
}
