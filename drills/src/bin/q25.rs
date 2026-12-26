// Question 25: Count a number
//
// Count how many times `target` appears.
//
// Example: count(vec![1, 2, 1], 1) -> 2
//
// Check: cargo test --bin q25

#![allow(dead_code, unused_variables, unused_imports)]

fn count(numbers: Vec<i32>, target: i32) -> usize {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q25
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(count(vec![1, 2, 1], 1), 2);
        assert_eq!(count(vec![1, 2, 1], 9), 0);
        assert_eq!(count(vec![], 1), 0);
    }
}
