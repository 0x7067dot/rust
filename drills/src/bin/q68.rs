// Question 68: Two writers at once
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Only one `&mut` borrow of a value can be in use at a time. Reorder the lines so
// that both words are still added, in the same order.
//
// Example: greeting() -> "hello world"
//
// Hint: a borrow ends at its last use, not at the end of the block.
//
// Check: cargo test --bin q68

#![allow(dead_code, unused_variables, unused_imports)]

fn greeting() -> String {
    let mut text = String::new();
    let first = &mut text;
    let second = &mut text;
    first.push_str("hello");
    second.push_str(" world");
    text
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q68
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(greeting(), "hello world");
    }
}
