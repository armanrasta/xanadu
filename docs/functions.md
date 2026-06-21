# Functions and Pipelines

Functions are first-class citizens in Xanadu, and pipelines provide a clean way to chain transformations.

## Defining Functions

Functions are defined using the `fn` keyword.

```Xanadu
fn add(a: Int, b: Int) -> Int {
    return a + b
}
```

If the last expression in a function doesn't end in a semicolon, it is treated as the return value (implicit return).

```Xanadu
fn multiply(a: Int, b: Int) -> Int {
    a * b
}
```

## Lambdas (Anonymous Functions)

You can create anonymous functions using the fat arrow `=>` syntax.

```Xanadu
let square = (x) => x * x
println(square(5)) // 25
```

## Pipelines

One of Xanadu's most powerful features is the pipeline operator `|>`. It allows you to pass the result of one expression as the first argument to the next function. This makes complex data transformations easy to read.

```Xanadu
fn double(n: Int) -> Int { n * 2 }
fn increment(n: Int) -> Int { n + 1 }

let result = 5 |> double() |> increment()
// Equivalent to: increment(double(5))
// result is 11
```

Pipelines are especially useful when working with collections and visual output.

```Xanadu
data
|> filter_valid()
|> transform_to_report()
|> show()
```

Next, let's explore [Data Structures](data-structures.md).
