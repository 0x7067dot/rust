// Question 72: A reference to nothing
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// `name` is dropped when the function ends, so a reference to it would point at
// nothing. Rust refuses to compile that. Fix the function.
//
// Example: make_name() -> "Ferris"
//
// Hint: ignore the compiler's suggestion to add `'static`. Hand over the
// value itself instead of a reference.
//
// Check: cargo test --bin q72

#![allow(dead_code, unused_variables, unused_imports)]

fn make_name() -> &String {
    let name = String::from("Ferris");
    &name
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q72
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(make_name(), "Ferris");
    }
}
