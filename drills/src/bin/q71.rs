// Question 71: First word
//
// Return the first word as a borrowed piece of the original text, or "" if there
// are no words. Don't create a `String`.
//
// Example: first_word("hello big world") -> "hello"
//
// Hint: loop with `for word in text.split_whitespace()` and return straight away.
//
// Check: cargo test --bin q71

#![allow(dead_code, unused_variables, unused_imports)]

fn first_word(text: &str) -> &str {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q71
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(first_word("hello big world"), "hello");
        assert_eq!(first_word("  rust"), "rust");
        assert_eq!(first_word(""), "");
    }
}
