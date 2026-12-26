// Question 24: Keep the even numbers
//
// Return a new vector with only the even numbers, in the same order.
//
// Example: evens(vec![1, 2, 3, 4]) -> [2, 4]
//
// Check: cargo test --bin q24

#![allow(dead_code, unused_variables, unused_imports)]

fn evens(numbers: Vec<i32>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q24
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(evens(vec![1, 2, 3, 4]), vec![2, 4]);
        assert_eq!(evens(vec![1, 3]), Vec::<i32>::new());
        assert_eq!(evens(vec![-2, 0, 5]), vec![-2, 0]);
    }
}
