// Question 37: Most frequent number
//
// Return the number that appears most often, or `None` for an empty vector.
// If there is a tie, return the smallest of the tied numbers.
//
// Example: most_frequent(vec![4, 7, 7, 4, 7]) -> Some(7)
//
// Hint: count with a `HashMap`, then loop over it with
// `for (number, count) in counts`. The map gives its pairs in no fixed order,
// so you must handle ties yourself.
//
// Check: cargo test --bin q37

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

fn most_frequent(numbers: Vec<i32>) -> Option<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q37
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(most_frequent(vec![4, 7, 7, 4, 7]), Some(7));
        assert_eq!(most_frequent(vec![9, 2, 9, 2, 5]), Some(2));
        assert_eq!(most_frequent(vec![-1]), Some(-1));
        assert_eq!(most_frequent(vec![]), None);
    }
}
