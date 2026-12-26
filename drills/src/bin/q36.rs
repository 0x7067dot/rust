// Question 36: Count each letter
//
// Count how many times each letter appears. A `HashMap` stores a value for each
// key: here, a count for each `char`.
//
// Example: letter_counts("noon") -> {'n': 2, 'o': 2}
//
// Hint: `*map.entry(c).or_insert(0) += 1;` starts a missing key at 0, then adds
// 1. The `*` means "the value inside".
//
// Check: cargo test --bin q36

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

fn letter_counts(text: &str) -> HashMap<char, u32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q36
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(letter_counts("noon"), HashMap::from([('n', 2), ('o', 2)]));
        assert_eq!(
            letter_counts("abca"),
            HashMap::from([('a', 2), ('b', 1), ('c', 1)])
        );
        assert!(letter_counts("").is_empty());
    }
}
