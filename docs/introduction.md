# Introduction to Xanadu

Xanadu is a modern programming language designed with a unique philosophy: **Visual Result First**. While most programming languages treat output as an afterthought—usually just text printed to a console—Xanadu integrates visual representation into the core of the language.

## Philosophy

The name **Xanadu** represents a place of magnificent beauty and luxury. In the context of programming, we believe the experience of seeing your code's results should be just as magnificent.

Xanadu bridges the gap between **logic** and **light**. It is designed for developers who want to understand their data structures at a glance, without having to write custom logging or debugging tools.

### Why Xanadu?

1.  **Intrinsic Visuals**: Data structures in Xanadu know how to render themselves. Whether it's a simple list or a complex nested struct, Xanadu can visualize it interactively.
2.  **Dual Execution Model**: Xanadu features both a fast tree-walk interpreter for development and a high-performance bytecode VM for execution.
3.  **Modern Syntax**: Inspired by the best features of Rust, Python, and Elixir, Xanadu offers a clean, expressive syntax that stays out of your way.

## The Visual Result

The core of Xanadu's visual power lies in the `show()` function. Unlike a standard `print` or `println`, `show()` interacts with a **Renderer** to create a visual representation of the data.

```Xanadu
let users = [
    { name: "Alice", role: "Admin" },
    { name: "Bob",   role: "User" }
]

show(users)
```

In a terminal environment, this might render a beautifully formatted table with box-drawing characters. In a graphical environment, it could open an interactive window where you can explore the data.

## Getting Started

Ready to dive in? Head over to the [Getting Started](getting-started.md) guide to install Xanadu and write your first program.
