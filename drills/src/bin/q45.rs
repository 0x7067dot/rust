// Question 45: Return the text and its length
//
// Return the text together with its length. No `.clone()`.
//
// Example: with_length("hello") -> ("hello", 5)
//
// Hint: `(text, text.len())` doesn't compile, because `text` moves into the
// tuple first. Get the length before that.
//
// Check: cargo test --bin q45

#![allow(dead_code, unused_variables, unused_imports)]

fn with_length(text: String) -> (String, usize) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q45
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(with_length("hello".to_string()), ("hello".to_string(), 5));
        assert_eq!(with_length(String::new()), (String::new(), 0));
    }
}
