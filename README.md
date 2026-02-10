# Luma – Visual Result Language

A modern programming language designed for creating visual results with elegance and simplicity. Luma combines a clean syntax with a powerful runtime, supporting both an interpreter and a bytecode VM for flexible execution.

## Features

- **Clean, Expressive Syntax** – Inspired by modern languages like Rust, Python, and Elixir
- **Dual Execution Models** – Interpreter for quick feedback, VM for performance
- **First-Class Functions** – Functions, lambdas, and closures
- **Rich Data Types** – Integers, floats, strings, lists, maps, structs, iterators
- **Strong Type System** – Type inference with compile-time checking
- **Pattern Matching** – Powerful match expressions for elegant control flow
- **String Interpolation** – Embed expressions directly in strings
- **Visual Output** – Built-in `show()` for displaying results
- **Flexible Iteration** – Ranges, lists, and custom iterators
- **Method Chaining** – Pipeline operator (`|>`) for clean composition

## Installation

```bash
git clone https://github.com/armanrasta/luma.git
cd luma
cargo build --release
```

The executable will be at lumac.

## Quick Start

### Running a File

```bash
lumac run examples/hello.luma
```

### Interactive REPL

```bash
lumac repl
# or just:
lumac
```

### Compile to Bytecode

```bash
lumac compile examples/hello.luma
lumac build examples/hello.luma
lumac vm examples/hello.luma
```
