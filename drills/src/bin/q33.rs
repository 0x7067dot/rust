// Question 33: Count unique numbers
//
// Count how many different numbers there are. A `HashSet` keeps only one of each
// value.
//
// Example: unique(vec![1, 2, 2, 3, 3]) -> 3
//
// Hint: `HashSet::new()`, then `.insert(n)` and `.len()`.
//
// Check: cargo test --bin q33

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashSet;

fn unique(numbers: Vec<i32>) -> usize {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q33
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(unique(vec![1, 2, 2, 3, 3]), 3);
        assert_eq!(unique(vec![4, 4, 4]), 1);
        assert_eq!(unique(vec![]), 0);
    }
}
