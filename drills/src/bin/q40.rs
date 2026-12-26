// Question 40: Two sum (part 2 finale)
//
// Find two different positions whose numbers add up to `target`. Return the
// indexes, smaller first, or `None`. The tests have at most one answer.
//
// Example: two_sum(vec![2, 7, 11], 9) -> Some((0, 1))
//
// First solve it with two nested loops. Then try it with one loop and a
// `HashMap` that remembers the index of each number seen so far.
// Hint: `map.get(&key)` returns an `Option`; `if let Some(&i) = map.get(&key)`
// unpacks it.
//
// Check: cargo test --bin q40

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

fn two_sum(numbers: Vec<i32>, target: i32) -> Option<(usize, usize)> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q40
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(two_sum(vec![2, 7, 11], 9), Some((0, 1)));
        assert_eq!(two_sum(vec![3, 5, 3], 6), Some((0, 2)));
        assert_eq!(two_sum(vec![5, 1], 10), None);
    }
}
