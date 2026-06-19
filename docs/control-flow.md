# Control Flow

Control flow in Xanadu is expressive and expression-oriented.

## If Expressions

`if` statements in Xanadu are actually expressions—they return the value of the branch that was executed.

```Xanadu
let status = if score > 50 {
    "Passed"
} else {
    "Failed"
}
```

## Match Expressions

The `match` expression provides powerful pattern matching, similar to Rust or Elixir. It ensures that you handle different cases of data cleanly.

```Xanadu
let value = 42

match value {
    0 => println("Zero"),
    1..10 => println("Small number"),
    42 => {
        println("The Answer!")
        show("Found 42")
    },
    _ => println("Something else")
}
```

Patterns can be literals, ranges (`..`), or the wildcard `_`.

## Loops

Xanadu provides several ways to iterate.

### For Loops
The `for` loop is used to iterate over a range or a collection.

```Xanadu
// Iterate over a range
for i in 0..5 {
    println(i)
}

// Iterate over a list
let items = ["apple", "banana", "cherry"]
for item in items {
    show(item)
}
```

### While Loops
The `while` loop executes as long as a condition remains true.

```Xanadu
var count = 5
while count > 0 {
    println(count)
    count -= 1
}
```

### Break and Continue
You can use `break` to exit a loop early and `continue` to skip the rest of the current iteration.

Next, learn how to organize logic with [Functions and Pipelines](functions.md).
