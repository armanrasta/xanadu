# Data Structures

Xanadu provides several built-in ways to organize your data, all of which are designed to be visualized easily.

## Lists

Lists are ordered collections of values. They are created using square brackets `[]`.

```Xanadu
let numbers = [10, 20, 30]
println(numbers[0]) // 10

let mixed = [1, "two", 3.0] // Lists can be heterogeneous
```

## Maps

Maps store key-value pairs. They are created using curly braces `{}` and colons `:`.

```Xanadu
let user = {
    "id": 1,
    "name": "Alice",
    "active": true
}

println(user["name"])
```

## Structs

Structs allow you to define custom data types with named fields.

```Xanadu
struct Point {
    x: Int,
    y: Int
}

let p = Point { x: 10, y: 20 }
println(p.x)
```

## Visualizing Structures

The true power of Xanadu's data structures is revealed when using `show()`.

-   **Lists** can be rendered as interactive lists or sequences.
-   **Maps** can be rendered as property grids.
-   **Lists of Maps** (or Structs) are automatically recognized and can be rendered as **Data Tables**.

```Xanadu
let table = [
    { "Name": "Alice", "Score": 95 },
    { "Name": "Bob",   "Score": 88 }
]

show(table) // Renders a formatted table in the terminal
```

Next, learn more about how [Visual Output](visual-output.md) works.
