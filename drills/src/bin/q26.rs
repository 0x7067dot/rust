// Question 26: Largest in a vector
//
// Return the largest number, or `None` if the vector is empty.
// Write the loop yourself instead of using `.max()`.
//
// Example: largest(vec![3, 9, 2]) -> Some(9)
//
// Hint: check `numbers.is_empty()` first. Don't start `best` at 0: all the
// numbers might be negative.
//
// Check: cargo test --bin q26

#![allow(dead_code, unused_variables, unused_imports)]

fn largest(numbers: Vec<i32>) -> Option<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q26
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(largest(vec![3, 9, 2]), Some(9));
        assert_eq!(largest(vec![-3, -9]), Some(-3));
        assert_eq!(largest(vec![]), None);
    }
}
