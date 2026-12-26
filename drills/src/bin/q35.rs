// Question 35: Numbers in common
//
// Return the numbers that appear in both vectors, sorted, each only once.
//
// Example: common(vec![3, 1, 2, 3], vec![3, 2, 5]) -> [2, 3]
//
// Hint: a set can be built from a vector: `let set: HashSet<i32> =
// a.into_iter().collect();`. Then use `.contains(&n)` and, at the end,
// `.sort()`. A set has no order of its own.
//
// Check: cargo test --bin q35

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashSet;

fn common(a: Vec<i32>, b: Vec<i32>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q35
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(common(vec![3, 1, 2, 3], vec![3, 2, 5]), vec![2, 3]);
        assert_eq!(common(vec![1, 1], vec![1, 1]), vec![1]);
        assert_eq!(common(vec![1], vec![2]), Vec::<i32>::new());
    }
}
