use std::env;
use std::fs;
use colored::*;
use xanaduc::parser;
use rustyline::DefaultEditor;

use xanaduc::lexer::Lexer;
use xanaduc::parser::Parser;
use xanaduc::interpreter::Interpreter;
use xanaduc::renderer::TerminalRenderer;
use xanaduc::compiler::Compiler;
use xanaduc::vm::VM;

fn main() {
    let args: Vec<String> = env::args().collect();
    let bin_name = "Xanadu";

    let check_ext =|path: &str| -> bool {
        if path.ends_with(".xa") || path.ends_with(".xac") {
            true
        } else {
            eprintln!(
                "{}: Invalid file extension '{}'. Only .xa or .xac allowed.", 
                "Error".red().bold(), 
                path
            );
            false        
        }
    };

    match args.get(1).map(|s| s.as_str()) {
        Some("run") => {
            if let Some(file) = args.get(2) {
                if !check_ext(file){ return; }
                
                if file.ends_with(".xac"){
                    // todo!("Binary Runner");
                    eprintln!("Binary execution not yet implemented yet :/");

                }else {
                    run_file(file);
                }

            } else {
                eprintln!("{}: xanadu run <file.xa>", "Usage".yellow().bold());
            }
        }
        Some("compile") | Some("build") | Some("vm") =>{
            if let Some(file) = args.get(2) {
                if file.ends_with(".xac"){
                    // todo!("Binary Runner");
                    eprintln!("Binary execution not yet implemented yet :/");

                }else {
                    run_file_compiler(file);
                    }
                } else {
                eprintln!("{}: {} compile <file.xa>", "Usage".yellow().bold(), bin_name);
            }
        }
        Some("repl") | None => {
            repl();
        }
        Some(file) if file.ends_with(".xa") => {
            run_file(file);
        }
        Some(cmd) => {
            eprintln!("{}: Unknown command '{}'", "Error".red().bold(), cmd);
            eprintln!("{}: xanadu [run <file> | repl]", "Usage".yellow().bold());
        }
    }
}

fn run_file(path: &str) {
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            TerminalRenderer::render_error("File Error", &format!("{}", e), 0, 0);
            return;
        }
    };

    run_source(&source, &mut Interpreter::new());
}

fn run_source(source: &str, interpreter: &mut Interpreter) {
    // Lex
    let tokens = Lexer::new(source).tokenize();

    // Check for lexer errors
    for tok in &tokens {
        if let xanaduc::lexer::Token::Error(msg) = &tok.token {
            TerminalRenderer::render_error(
                "Syntax Error",
                msg,
                tok.span.line,
                tok.span.col,
            );
            return;
        }
    }

    // Parse
    let ast = match Parser::new(tokens).parse() {
        Ok(ast) => ast,
        Err(e) => {
            TerminalRenderer::render_error(
                "Parse Error",
                &e.message,
                e.span.line,
                e.span.col,
            );
            return;
        }
    };

    // Evaluate
    let result = match interpreter.run(&ast) {
        Ok(val) => val,
        Err(e) => {
            TerminalRenderer::render_error("Runtime Error", &e.message, 0, 0);
            return;
        }
    };

    // Render output
    TerminalRenderer::render_output(&interpreter.output);
    interpreter.output.clear();

    // If there's a final value and no explicit output, show it
    if !matches!(result, xanaduc::interpreter::Value::Nil) {
        // Only show if there was no explicit show() or println()
    }
}

fn run_file_compiler(path: &str){
    let source = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            TerminalRenderer::render_error("File Error", &format!("{}", e), 0, 0);
            return;
        }
    };

    let tokens = Lexer::new(&source).tokenize();

    let ast = match Parser::new(tokens).parse() {
        Ok(ast) => ast,
        Err(e) => {
            TerminalRenderer::render_error("Parse Error", &e.message, e.span.line, e.span.col);
            return;
        }
    };

    // 1. Compile AST -> Bytecode
    let compiler = Compiler::new();
    let function = match compiler.compile(&ast) {
        Ok(func) => func,
        Err(e) => {
            TerminalRenderer::render_error("Compile Error", &e.message, e.line as usize, 0);
            return;
        }
    };
    // Optional: Print bytecode for debugging
    // function.chunk.disassemble("Main");

    println!("{}", "Running VM...".dimmed());

    // 2. Run bytecode on VM
    let mut vm = VM::new();
    match vm.run(&function) {
        Ok(_) => {
            // Display VM Output
            for item in vm.output {
                match item {
                    xanaduc::vm::VMOutput::Text(t) => println!("{}", t),
                    xanaduc::vm::VMOutput::Visual(v) => {
                        // Ideally we bridge this to TerminalRenderer
                        // For now, let's just print the VM value representation
                        // to prove it works
                        println!("Visual Result: {}", v);
                    }
                }
            }
        }
        Err(e) => {
                TerminalRenderer::render_error("VM Error", &e.message, 0, 0);
        }
    }
}


fn repl() {
    println!();
    println!("  {}", "╭─────────────────────────────────╮".bright_blue());
    println!("  {} {:<32}{}", "│".bright_blue(), " Xanadu v0.1.0".white().bold(), "│".bright_blue());
    println!("  {} {:<32}{}", "│".bright_blue(), " Visual Result Language".dimmed(), "│".bright_blue());
    println!("  {} {:<32}{}", "│".bright_blue(), " Type 'exit' to quit".dimmed(), "│".bright_blue());
    println!("  {}", "╰─────────────────────────────────╯".bright_blue());
    println!();

    let mut interpreter = Interpreter::new();
    let mut rl = DefaultEditor::new().expect("Failed to create editor");

    loop {
        let prompt = format!("{} ", "xanadu ›".bright_blue().bold());
        
        match rl.readline(&prompt) {
            Ok(line) => {
                let input = line.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                if input == "exit" || input == "quit" {
                    println!("  {}", "Goodbye! 👋".dimmed());
                    break;
                }

                rl.add_history_entry(input).ok();

                // Lex
                let tokens = Lexer::new(input).tokenize();

                // Check for lex errors
                let mut has_errors = false;
                for tok in &tokens {
                    if let xanaduc::lexer::Token::Error(msg) = &tok.token {
                        TerminalRenderer::render_error("Syntax Error", msg, tok.span.line, tok.span.col);
                        has_errors = true;
                    }
                }
                if has_errors { continue; }

                // Parse
                let ast = match Parser::new(tokens).parse() {
                    Ok(ast) => ast,
                    Err(e) => {
                        TerminalRenderer::render_error("Parse Error", &e.message, e.span.line, e.span.col);
                        continue;
                    }
                };

                // Evaluate
                let result = match interpreter.run(&ast) {
                    Ok(val) => val,
                    Err(e) => {
                        TerminalRenderer::render_error("Runtime Error", &e.message, 0, 0);
                        continue;
                    }
                };

                // Render any output (println, show)
                TerminalRenderer::render_output(&interpreter.output);
                interpreter.output.clear();

                // In REPL, always show the last result visually
                // unless it's Nil or was already shown
                if !matches!(result, xanaduc::interpreter::Value::Nil 
                    | xanaduc::interpreter::Value::Function { .. }
                    | xanaduc::interpreter::Value::BuiltIn(_)) 
                {
                    TerminalRenderer::render_visual(&result);
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted) => {
                println!("  {}", "Ctrl-C".dimmed());
                break;
            }
            Err(rustyline::error::ReadlineError::Eof) => {
                break;
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
}