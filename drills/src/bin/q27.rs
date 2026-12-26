// Question 27: Find the position
//
// Return the index of the first `target`, or `None` if it isn't there.
//
// Example: position(vec![5, 6, 7], 6) -> Some(1)
//
// Hint: loop over the indexes with `for i in 0..numbers.len()`.
//
// Check: cargo test --bin q27

#![allow(dead_code, unused_variables, unused_imports)]

fn position(numbers: Vec<i32>, target: i32) -> Option<usize> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q27
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(position(vec![5, 6, 7], 6), Some(1));
        assert_eq!(position(vec![5, 5], 5), Some(0));
        assert_eq!(position(vec![5], 1), None);
    }
}
