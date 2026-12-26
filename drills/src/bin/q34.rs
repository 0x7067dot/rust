// Question 34: First repeated number
//
// Return the first number that you have already seen while reading from left to
// right, or `None` if nothing repeats.
//
// Example: first_repeat(vec![3, 1, 4, 1, 3]) -> Some(1)
//
// Hint: `.insert(n)` returns `false` if the value was already in the set.
//
// Check: cargo test --bin q34

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashSet;

fn first_repeat(numbers: Vec<i32>) -> Option<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q34
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(first_repeat(vec![3, 1, 4, 1, 3]), Some(1));
        assert_eq!(first_repeat(vec![2, 2]), Some(2));
        assert_eq!(first_repeat(vec![1, 2, 3]), None);
    }
}
