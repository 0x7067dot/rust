// Question 23: First and last
//
// Return the first and last numbers of a vector that has at least one number.
//
// Example: ends(vec![7, 8, 9]) -> (7, 9)
//
// Hint: indexes start at 0, and `v.len()` is how many items there are.
//
// Check: cargo test --bin q23

#![allow(dead_code, unused_variables, unused_imports)]

fn ends(numbers: Vec<i32>) -> (i32, i32) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q23
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(ends(vec![7, 8, 9]), (7, 9));
        assert_eq!(ends(vec![5]), (5, 5));
    }
}
