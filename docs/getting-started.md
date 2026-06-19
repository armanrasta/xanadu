# Getting Started with Xanadu

This guide will help you set up Xanadu on your machine and run your first "Visual Result" program.

## Installation

Xanadu is built with Rust. To compile it from source, you will need the Rust toolchain installed (including `cargo`).

1.  **Clone the Repository**:
    ```bash
    git clone https://github.com/armanrasta/Xanadu.git
    cd Xanadu
    ```

2.  **Build the Project**:
    ```bash
    cargo build --release
    ```

3.  **Add to Path** (Optional):
    You can add the compiled binary to your system path for easier access.
    ```bash
    export PATH=$PATH:$(pwd)/target/release
    ```

The main executable is named `Xanaduc`.

## Your First Program

Create a file named `hello.xa` and add the following code:

```Xanadu
let greeting = "Hello, Xanadu!"
show(greeting)

let numbers = [1, 2, 3, 4, 5]
show(numbers)
```

## Running Your Code

There are several ways to execute Xanadu code using the `Xanaduc` CLI.

### 1. The Interpreter
The interpreter is great for quick testing and development. It executes the source code directly.

```bash
Xanaduc run hello.xa
```

### 2. The Bytecode VM
For better performance, you can use the Virtual Machine. The `vm` command compiles your code to bytecode in memory and executes it immediately.

```bash
Xanaduc vm hello.xa
```

### 3. Compiling to a Binary
You can also compile your Xanadu source code into a `.xac` bytecode file for distribution.

```bash
Xanaduc build hello.xa
# This creates hello.xac
Xanaduc run hello.xac
```

## Interactive REPL

Xanadu comes with an interactive Read-Eval-Print Loop (REPL) where you can experiment with the language in real-time.

Simply run:
```bash
Xanaduc
```

Now that you've got Xanadu running, let's explore the [Basic Syntax](basics.md).
