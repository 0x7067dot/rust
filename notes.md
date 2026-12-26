# Rust Notes

My questions and their answers, in the order I asked them.

## 1. Setup

### What is installed for Rust on my Mac, and why?

| Tool | What it does | Needed? |
|---|---|---|
| `rustc` | Compiler: turns `.rs` files into a runnable program | Yes |
| `cargo` | Creates, builds, runs and tests projects; downloads libraries | Yes, used daily |
| Standard library | Ready-made code: `String`, `Vec`, `println!` | Yes |
| Linker (from Apple's Command Line Tools) | Joins compiled pieces into one runnable file | Yes |
| `rustfmt` | Formats code | Optional |
| `clippy` | Suggests better ways to write code | Optional |
| `rust-analyzer` | VS Code extension: autocomplete, type hints, inline errors | Optional |

### How do I check my Rust version and update it?

Check with `rustc --version`, update with `brew upgrade rust`.

My Rust comes from Homebrew, so `rustup update`, which many tutorials mention, does not work here.

### What are the ways to start a Rust file?

1. **Single file:** write `main.rs`, compile it with `rustc main.rs`, run `./main`. Good for quick experiments.
2. **New Cargo project:** `cargo new my_app`. The usual way.
3. **Cargo in an existing folder:** `cargo init`.
4. **Library:** `cargo new my_lib --lib`. Code for other programs to use; it has no `main`, so it can't be run directly.

A Cargo project has two important files:

- `Cargo.toml`: the project's name, Rust edition and libraries
- `src/main.rs`: the code (`src/lib.rs` for a library)

### What does each part of the first program mean?

```rust
fn main() {
    println!("Hello!");
}
```

- `fn` defines a function.
- `main` is where every runnable program starts.
- `println!` prints a line. The `!` means it is a macro (code that generates code), not a normal function.
- `;` ends a statement.

### What is the `target` folder?

Where Cargo puts everything it builds: the runnable programs (in `target/debug/`) and saved intermediate files that make the next build faster.

- Cargo creates it automatically when I build, run, check or test.
- It is safe to delete, by hand or with `cargo clean`. The next build recreates it.
- It can get large, and it is rebuilt from my code, so it is not committed to git (`.gitignore` excludes it).

### What does `cargo new lessons/02-variables --name variables` mean?

| Part | Meaning |
|---|---|
| `cargo` | Run Cargo |
| `new` | Create a new package |
| `lessons/02-variables` | The folder to create it in |
| `--name variables` | What to call the package |

Without `--name`, Cargo uses the folder's name as the package name. `02-variables` is not allowed as a package name because it starts with a digit, so the name has to be given separately.

The folder name is where the code lives; the package name is what I use in commands: `cargo run -p variables`.

## 2. Variables and memory

### What does immutability mean?

Immutability is simply a compiler rule: don't change that value, for safety. The memory itself isn't locked; the compiler just refuses to build code that changes it.

- `let x = 5;` can't change
- `let mut x = 5;` can change

### Where are values stored?

There are two places: the **stack** and the **heap**.

**Simple values** (`i32`, `bool`, `char`) sit directly in the variable, on the stack. No heap involved.

**Values that can grow** (`String`, `Vec`) use both:

- the heap stores the actual value
- the stack stores a pointer to it, with some metadata (length and capacity)
- the variable is that pointer + metadata bundle

```
let x = 5;                     stack: x = 5

let s = String::from("Sam");   stack: s = { pointer, length: 3, capacity: 3 }
                                              │
                               heap:          └──► S a m
```

**Pointer, not reference:** in Rust, a reference (`&s`) is a separate thing. It lets me use a value without owning it.

### When is memory freed?

Each value has one owner, usually a variable. When the owner goes out of scope (normally at the closing `}`), Rust frees the memory automatically. This is called **drop**.

- `s` owns its heap text, so the text is freed when `s` goes out of scope.
- A reference going out of scope frees nothing, because it doesn't own the value.
- `mut` has no effect on when memory is freed.

## 3. Conditions, functions and ranges

- `()` is not needed around an `if` condition.
- A function may not return anything. Technically it then returns `()`, called unit, which means "nothing useful".
- `a..=b` is [a, b], so it includes `b`. `a..b` is [a, b), so it doesn't. It is usually written without spaces.
- In an `if` / `else if` chain, only the first true condition runs, so the most specific check goes first (in FizzBuzz, "both 3 and 5").

# Rust: `let` vs `const`, immutable vs mutable

## Key point: a `const` name can't be reused by `let`

```rust
const LIMIT: i32 = 10;
let LIMIT = 5;          // ERROR: refutable pattern
```

Rust reads `LIMIT` here as the constant's value, so the line means `let 10 = 5;`.

A `let` variable, by contrast, can be shadowed:

```rust
let x = 5;
let x = x + 1;          // OK: a new x, hides the old one
```

Precise limits of the rule:

- Two `const`s with the same name in the **same** scope are an error.
- An **inner** block may declare its own `const` with the same name, which hides the outer one.
- A `const` can be *used* as many times as you like.

## Immutable vs mutable

This is a property of the **binding**, not of the type.

```rust
let a = 5;
a = 6;                  // ERROR: a is immutable

let mut b = 5;
b = 6;                  // OK
```

- `let` is immutable by default; `let mut` allows changes.
- `mut` is checked at compile time. It doesn't change memory allocation.
- Mutating changes the existing variable. Shadowing creates a new one, which may have a different type.
- Exception: types with interior mutability (`Cell`, `AtomicU32`) can change without `mut`.

## `let` vs `const`

| | `let` | `const` |
|---|---|---|
| Value known | can be at runtime | must be at compile time |
| Mutable | with `mut` | never |
| Type annotation | usually inferred | required |
| Where | inside functions and blocks | anywhere, including module level |
| Memory | a variable (conceptually on the stack for `i32`) | value substituted at each use |
| Naming | `snake_case` | `UPPER_CASE` |

```rust
const MAX_RETRIES: u32 = 3;   // fixed named value
let attempts = 0;             // ordinary variable
``` 

# Rust data types cheatsheet

## Key point: every value has one type, fixed at compile time

The compiler usually infers it. Annotate when it can't.

```rust
let x = 5;                              // i32 (default integer)
let y = 2.5;                            // f64 (default float)
let n: u64 = "42".parse().unwrap();     // annotation needed
```

## Scalar types (a single value)

| Type | Options | Size | Example |
|---|---|---|---|
| Signed integer | `i8 i16 i32 i64 i128 isize` | 1 to 16 bytes, `isize` = pointer size | `-7` |
| Unsigned integer | `u8 u16 u32 u64 u128 usize` | same | `7` |
| Float | `f32 f64` | 4, 8 bytes | `3.14` |
| Boolean | `bool` | 1 byte | `true` |
| Character | `char` | 4 bytes (one Unicode scalar value) | `'a'` |

- Use `usize` for indexes and lengths.
- Integer overflow panics in debug builds and wraps in default release builds.
- No implicit conversion: use `as`, `From` or `TryFrom`.

## Compound types

```rust
let t: (i32, f64, char) = (1, 2.0, 'c');   // tuple: mixed types, fixed length
let first = t.0;

let a: [i32; 3] = [1, 2, 3];               // array: one type, fixed length
let second = a[1];

let s: &[i32] = &a[0..2];                  // slice: borrowed view, no copy
```

`()` is the unit type: an empty tuple, meaning "no meaningful value".

## Text

| Type | What it is | Can grow? |
|---|---|---|
| `String` | owned text, characters on the heap | yes, if `mut` |
| `&str` | borrowed view of text | no |

```rust
let a: &str = "hi";
let mut b: String = String::from("hi");
b.push_str(" there");
```

## Common collections

```rust
use std::collections::{HashMap, HashSet};

let v: Vec<i32> = vec![1, 2, 3];                  // growable list
let mut m: HashMap<String, i32> = HashMap::new(); // key to value
let mut seen: HashSet<u64> = HashSet::new();      // unique values
```

## Your own types

```rust
struct Txn { id: u64, amount: f64 }     // groups fields

enum Status { Clear, Flagged(String) }  // exactly one of several variants
```

## Built-in enums you'll meet everywhere

| Type | Variants | Use |
|---|---|---|
| `Option<T>` | `Some(T)`, `None` | a value that may be missing |
| `Result<T, E>` | `Ok(T)`, `Err(E)` | an operation that may fail |

## Copy vs move

```rust
let a = 5;
let b = a;              // copied: a still usable

let s = String::from("hi");
let t = s;              // moved: s no longer usable
```

Scalars are `Copy`. Tuples and arrays are `Copy` only if all their elements are. `String`, `Vec` and `HashMap` move.

# Rust symbols cheatsheet

## Key point: `::` looks inside a module or type, `.` works on a value

```rust
let mut v = Vec::new();   // :: function belonging to the type Vec
v.push(1);                // .  method on the value v
```

## Paths, calls and macros

| Symbol | Meaning | Example |
|---|---|---|
| `::` | path separator | `std::collections::HashMap` |
| `.` | field or method of a value | `v.len()`, `t.0` |
| `name!` | macro call (code that writes code) | `println!("hi")` |
| `#[...]` | attribute: an instruction to the compiler | `#[derive(Debug)]` |

## Types and functions

| Symbol | Meaning | Example |
|---|---|---|
| `:` | "has type" | `let x: i32 = 5;` |
| `->` | return type | `fn f() -> i32` |
| `<T>` | generic type parameter | `Vec<i32>` |
| `;` | ends a statement; a final line without it is returned | `x + 1` |

## References

| Symbol | Meaning | Example |
|---|---|---|
| `&x` | borrow (read only) | `&v` |
| `&mut x` | borrow that can modify | `&mut v` |
| `*r` | follow a reference to its value | `*r += 1` |
| `'a` | lifetime: how long a reference stays valid | `&'a str` |

## Matching and control

| Symbol | Meaning | Example |
|---|---|---|
| `=>` | match arm: pattern, then result | `1 => "one",` |
| `_` | ignore / match anything | `_ => "other",` |
| `\|` | "or" between patterns | `1 \| 2 => "low",` |
| `\|x\|` | closure (inline function) parameters | `\|x\| x + 1` |
| `?` | on error or `None`, return early | `let n = s.parse::<i32>()?;` |
| `..` / `..=` | range, end excluded / included | `0..3`, `0..=3` |

## Operators

| Symbol | Meaning |
|---|---|
| `=` / `==` | assign / compare |
| `!x` | not (for integers, flips the bits) |
| `&&` / `\|\|` | and / or |

# Rust control flow

## Key point: blocks, `if`, `match` and `loop` can all produce values

```rust
let y = {
    let x = 3;
    x + 1            // no semicolon: this is the block's value (4)
};
```

With a semicolon (`x + 1;`) the value is thrown away and the block gives `()`.

## `if`

```rust
if n > 0 {
    println!("positive");
} else if n < 0 {
    println!("negative");
} else {
    println!("zero");
}

let label = if n > 0 { "up" } else { "down" };
```

- The condition must be a `bool`. `if n {}` doesn't compile for a number.
- When used as a value, all branches must give the same type.

## `match`

```rust
let size = match n {
    0 => "none",
    1 | 2 => "few",
    3..=9 => "some",
    _ => "many",
};
```

- Arms are checked top to bottom; the first match wins.
- Every possible value must be covered. `_` catches the rest.

## `if let`

For when only one pattern matters:

```rust
if let Some(x) = maybe {
    println!("{x}");
}
```

## Loops

| Loop | Use when | Can `break` with a value? |
|---|---|---|
| `loop` | repeat until you `break` | yes |
| `while` | repeat while a condition holds | no |
| `for` | walk over a range or collection | no |

```rust
let mut c = 0;
let result = loop {
    c += 1;
    if c == 10 {
        break c * 2;          // result = 20
    }
};

while c > 0 {
    c -= 1;
}

for i in 0..3 {               // 0, 1, 2
    println!("{i}");
}

for item in &v {              // borrows v, so it stays usable
    println!("{item}");
}
```

## `break` and `continue`

- `break` leaves the loop; `continue` skips to the next iteration.
- Both act on the innermost loop unless you name a label:

```rust
'outer: for i in 0..5 {
    for j in 0..5 {
        if i * j > 6 {
            break 'outer;
        }
    }
}
```