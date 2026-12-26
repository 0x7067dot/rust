// Question 78: Count words by borrowing
//
// Count how often each word appears. The keys are `&str`: they borrow from
// `text`, so no word is copied.
//
// Example: word_counts("go rust go") -> {"go": 2, "rust": 1}
//
// Think about it: what would happen to the map if `text` were dropped first? The
// compiler doesn't let that happen.
//
// Check: cargo test --bin q78

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<&str, u32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q78
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(
            word_counts("go rust go"),
            HashMap::from([("go", 2), ("rust", 1)])
        );
        assert!(word_counts("").is_empty());
    }
}
