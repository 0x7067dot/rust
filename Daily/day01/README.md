# Day 1: First programs

**You will learn:** printing, variables, functions, `if`/`else` and `for` loops.

**Before you start:** install Rust by following the [main README](../../README.md#setup).

## How to work through this page

1. Open a terminal in the top folder of this repository (the one containing `practice/`).
2. For each problem, create your own file in `practice/day01/src/bin/`, for example `my_hello.rs`. Each file in that folder is a separate program.
3. Type the code yourself instead of copying it.
4. Run it using the file name without `.rs`:

   ```sh
   cargo run -p day01 --bin my_hello
   ```

5. Try each problem before opening its solution.

## Problem 1: Hello, world

**Task:** print `Hello, world!`.

```rust
fn main() {
    println!("Hello, world!");
}
```

Line by line:

1. `fn main() {` defines a function called `main`. Every runnable Rust program starts there.
2. `println!("Hello, world!");` prints a line of text. The `!` means `println!` is a macro (code that generates code). The `;` ends the statement.
3. `}` closes the function.

**Break it on purpose:** remove the `!` and run it again. The compiler points at the mistake and suggests the fix. Reading these messages is a skill worth practising from day one.

Solution: [hello.rs](src/bin/hello.rs)

## Problem 2: Name and age

First, the idea. Variables can't change unless you say so:

```rust
fn main() {
    let x = 5;
    println!("x is {}", x);

    x = 6;
    println!("x is {}", x);
}
```

Line by line:

1. `let x = 5;` creates a variable `x` holding `5`.
2. `println!("x is {}", x);` prints it. The value of `x` replaces `{}`.
3. `x = 6;` tries to change `x`. **This does not compile:** ``cannot assign twice to immutable variable `x` ``.

To fix it, change the first line to `let mut x = 5;`. `mut` is short for mutable, meaning it can change.

**Task:** write a program that

1. stores a name in a variable that never changes
2. stores an age in a variable that can change
3. prints both
4. adds 1 to the age and prints both again

Expected output, if you use the name Sam and the age 20:

```
Sam is 20 years old
Sam is 21 years old
```

**Hint:** `age = age + 1;`, or the shorter form `age += 1;`, which does the same thing.

Solution: [variables.rs](src/bin/variables.rs)

## Problem 3: Even or odd

**Task:** for each number from 1 to 5, print whether it is even or odd.

```rust
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    for i in 1..=5 {
        if is_even(i) {
            println!("{} is even", i);
        } else {
            println!("{} is odd", i);
        }
    }
}
```

Line by line:

1. `fn is_even(n: i32) -> bool {` defines a function that takes a whole number (`i32`) and gives back true or false (`bool`).
2. `n % 2 == 0` checks whether the remainder after dividing by 2 is zero. It has no `;`, so it is the value the function returns.
3. `for i in 1..=5 {` repeats the block with `i` set to 1, 2, 3, 4 and 5. `1..5` would stop at 4.
4. `if is_even(i) {` runs the first block when the function returns true. The condition needs no `()` around it.
5. `} else {` runs the second block otherwise.

Solution: [even_odd.rs](src/bin/even_odd.rs)

## Problem 4: FizzBuzz

**Task:** for each number from 1 to 15, print

- `FizzBuzz` if it is divisible by both 3 and 5
- `Fizz` if it is divisible only by 3
- `Buzz` if it is divisible only by 5
- the number itself otherwise

Expected output:

```
1
2
Fizz
4
Buzz
Fizz
7
8
Fizz
Buzz
11
Fizz
13
14
FizzBuzz
```

**Hints:**

1. `&&` means "and".
2. Chain conditions with `else if`. Only the first one that is true runs, so think about which to check first.
3. Count your output lines. If there are fewer than 15, a case is missing.

Solution: [fizzbuzz.rs](src/bin/fizzbuzz.rs)

## Check yourself

You are ready for day 2 if you can answer these:

1. What is the difference between `let` and `let mut`?
2. Why does `n % 2 == 0` have no semicolon in `is_even`?
3. What is the difference between `1..5` and `1..=5`?
4. In FizzBuzz, why must the "both 3 and 5" check come first?

Day 1 also raised the question of where values live in memory. See [Variables and memory](../../notes.md#2-variables-and-memory) in the notes.
