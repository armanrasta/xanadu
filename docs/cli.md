# CLI Reference

The Xanadu compiler and runtime are accessed through the `Xanaduc` command.

## Usage Summary

```bash
Xanaduc [COMMAND] [FILE]
```

## Commands

### `Xanaduc` (No arguments)
Starts the interactive REPL.

### `run <file>`
Executes a file.
- If the file ends in `.xa`, it uses the **Interpreter**.
- If the file ends in `.xac`, it uses the **Bytecode VM**.

### `build <file.xa>`
Compiles the source file into a `.xac` bytecode binary file.
Alias: `compile`.

### `vm <file.xa>`
Compiles the source file to bytecode in memory and executes it using the VM immediately. This is usually faster than `run` for larger scripts.

## File Extensions

-   `.xa`: Xanadu source code.
-   `.xac`: Xanadu compiled bytecode.

## Environment Variables

-   `XANADU_LOG`: Set to `debug` or `trace` to see internal compiler/VM logs (requires debug build).
