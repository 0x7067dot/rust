// Question 28: Reverse a vector
//
// Return the numbers in reverse order. Don't use the built-in `.reverse()` or
// `.rev()`.
//
// Example: reversed(vec![1, 2, 3]) -> [3, 2, 1]
//
// Hint: `v.pop()` removes the last item and returns `Some(item)`, or `None`
// when the vector is empty. `while let Some(n) = v.pop() { ... }` loops until
// then. You'll need `let mut v = numbers;`.
//
// Check: cargo test --bin q28

#![allow(dead_code, unused_variables, unused_imports)]

fn reversed(numbers: Vec<i32>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q28
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(reversed(vec![1, 2, 3]), vec![3, 2, 1]);
        assert_eq!(reversed(vec![]), Vec::<i32>::new());
    }
}
