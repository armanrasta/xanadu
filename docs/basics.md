# Basic Syntax

Xanadu's syntax is designed to be familiar if you've used languages like Rust, JavaScript, or Python, but with its own visual-centric twists.

## Variables

Variables in Xanadu are declared using `let` (for immutable variables) or `var` (for mutable variables).

```Xanadu
let name = "Xanadu" // Immutable
var score = 0       // Mutable

score = 10          // OK
// name = "New"     // Error!
```

Xanadu uses **Type Inference**, meaning you don't always have to specify the type of a variable. However, you can provide explicit type annotations if you wish:

```Xanadu
let age: Int = 25
let pi: Float = 3.14
```

## Basic Types

Xanadu supports several built-in types:

-   **Int**: 64-bit signed integers (`42`, `-7`).
-   **Float**: 64-bit floating point numbers (`3.14`, `2.0`).
-   **Str**: UTF-8 strings (`"Hello Xanadu"`).
-   **Bool**: Boolean values (`true`, `false`).
-   **Nil**: Represents the absence of a value.

## Expressions and Operators

Most things in Xanadu are expressions, meaning they return a value.

### Arithmetic
Standard operators are supported: `+`, `-`, `*`, `/`, `%`.

```Xanadu
let result = (10 + 5) * 2
```

### Comparison
Standard comparison operators: `==`, `!=`, `<`, `>`, `<=`, `>=`.

### Logical
Logical operators: `and`, `or`, `not`.

```Xanadu
let is_valid = (score > 0) and (not is_finished)
```

## Comments

Xanadu supports both single-line and multi-line comments.

```Xanadu
// This is a single-line comment
let x = 10

/*
   This is a
   multi-line block comment
*/
let y = 20
```

## Printing vs Showing

Xanadu provides two ways to output data:

1.  `println(value)`: Prints the standard text representation to the console.
2.  `show(value)`: Triggers the **Visual Renderer** for a rich graphical or formatted representation.

Next, let's look at [Control Flow](control-flow.md).
