use std::env;
use std::fs;
use colored::*;
use lumac::parser;
use rustyline::DefaultEditor;

use lumac::lexer::Lexer;
use lumac::parser::Parser;
use lumac::interpreter::Interpreter;
use lumac::renderer::TerminalRenderer;
use lumac::compiler::Compiler;
use lumac::vm::VM;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1).map(|s| s.as_str()) {
        Some("run") => {
            if let Some(file) = args.get(2) {
                run_file(file);
            } else {
                eprintln!("{}: luma run <file.luma>", "Usage".yellow().bold());
            }
        }
        Some("compile") | Some("build") | Some("vm") =>{
            if let Some(file) = args.get(2) {
                run_file_compiler(file);
                } else {
                eprintln!("{}: luma compile <file.luma>", "Usage".yellow().bold());
            }
        }
        Some("repl") | None => {
            repl();
        }
        Some(file) if file.ends_with(".luma") => {
            run_file(file);
        }
        Some(cmd) => {
            eprintln!("{}: Unknown command '{}'", "Error".red().bold(), cmd);
            eprintln!("{}: luma [run <file> | repl]", "Usage".yellow().bold());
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
        if let lumac::lexer::Token::Error(msg) = &tok.token {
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
    if !matches!(result, lumac::interpreter::Value::Nil) {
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
                    lumac::vm::VMOutput::Text(t) => println!("{}", t),
                    lumac::vm::VMOutput::Visual(v) => {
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
    println!("  {} {:<32}{}", "│".bright_blue(), " LUMA v0.1.0".white().bold(), "│".bright_blue());
    println!("  {} {:<32}{}", "│".bright_blue(), " Visual Result Language".dimmed(), "│".bright_blue());
    println!("  {} {:<32}{}", "│".bright_blue(), " Type 'exit' to quit".dimmed(), "│".bright_blue());
    println!("  {}", "╰─────────────────────────────────╯".bright_blue());
    println!();

    let mut interpreter = Interpreter::new();
    let mut rl = DefaultEditor::new().expect("Failed to create editor");

    loop {
        let prompt = format!("{} ", "luma ›".bright_blue().bold());
        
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
                    if let lumac::lexer::Token::Error(msg) = &tok.token {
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
                if !matches!(result, lumac::interpreter::Value::Nil 
                    | lumac::interpreter::Value::Function { .. }
                    | lumac::interpreter::Value::BuiltIn(_)) 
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