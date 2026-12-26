# Rust Cheatsheet

Run `cargo` commands from the `rust/` folder.

## Version and updates

| Command | What it does |
|---|---|
| `rustc --version` | Show the compiler version |
| `cargo --version` | Show the Cargo version |
| `brew update` | Refresh Homebrew's list of available versions |
| `brew outdated rust` | Show whether an update exists (prints nothing if up to date) |
| `brew upgrade rust` | Update Rust and its tools |

## Create

| Command | What it does |
|---|---|
| `cargo new variables` | Start a new package in its own folder (names can't start with a digit) |
| `cargo new 02-variables --name variables` | Same, but with a folder name different from the package name |
| `cargo new my_lib --lib` | Start a library |
| `cargo new practice/day02` | Start a new day |
| `cargo init` | Turn the current folder into a Cargo project |

## Run

| Command | What it does |
|---|---|
| `cargo run -p day01 --bin fizzbuzz` | Build and run one program (`src/bin/fizzbuzz.rs`) from the `day01` package |
| `cargo run -p variables` | Build and run a package that has a single program |
| `cargo run` | Build and run the package in the current folder |
| `rustc main.rs` | Compile a single file without Cargo |
| `./main` | Run the program `rustc` produced |

## Check and clean up

| Command | What it does |
|---|---|
| `cargo check` | Check that the code compiles, without building a program (fast) |
| `cargo test` | Run tests |
| `cargo clippy` | Suggest better ways to write the code |
| `cargo fmt` | Format the code |
| `cargo clean` | Delete the `target/` folder |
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
