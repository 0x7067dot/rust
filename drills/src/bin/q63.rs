// Question 63: Count the long words
//
// Count the words with at least `min` letters, only borrowing the words.
//
// Example: count_long(["a", "rust", "borrow"], 4) -> 2
//
// Check: cargo test --bin q63

#![allow(dead_code, unused_variables, unused_imports)]

fn count_long(words: &[String], min: usize) -> usize {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q63
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let words = vec!["a".to_string(), "rust".to_string(), "borrow".to_string()];
        assert_eq!(count_long(&words, 4), 2);
        assert_eq!(count_long(&words, 10), 0);
    }
}
