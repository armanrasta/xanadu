# Visual Output

The defining feature of Xanadu is its focus on visual results. This is achieved through a decoupled architecture involving the **Bridge API** and **Renderers**.

## The `show()` Function

`show()` is a built-in function that takes any value and sends it to the active renderer. Unlike `println()`, which converts a value to a string, `show()` preserves the structure of the data so the renderer can decide how best to display it.

```Xanadu
show(my_complex_data)
```

## How it Works

1.  **Value Analysis**: The Xanadu runtime (Interpreter or VM) takes the value passed to `show()`.
2.  **Bridge API**: The value is passed through the Bridge API, which translates internal Xanadu values into a format that Renderers can understand.
3.  **Active Renderer**: The translated value is sent to the current Renderer (e.g., Terminal, Web, or Desktop).
4.  **Rendering**: The Renderer applies visual logic—like box-drawing for tables, coloring for types, or layout for trees—to display the data.

## Available Renderers

### Terminal Renderer
The default renderer for the CLI. It uses ANSI escape codes and Unicode box-drawing characters to create beautiful, formatted output directly in your terminal.

-   **Tables**: Automatically created for lists of objects/structs.
-   **Trees**: Used for nested structures.
-   **Syntax Highlighting**: Values are colored based on their type.

### Future Renderers
The Xanadu roadmap includes:
-   **Web Renderer**: For interactive data exploration in browsers.
-   **WGPU Renderer**: For high-performance desktop window rendering and visualizations.

## Customizing Visualization

While currently automatic, future versions of Xanadu will allow developers to provide "Hints" to the renderer on how a specific type should be visualized (e.g., as a chart instead of a table).

Next, check the [CLI Reference](cli.md) for all compiler commands.
