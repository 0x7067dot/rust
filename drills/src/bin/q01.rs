// Question 1: Add two numbers
//
// Return the sum of `a` and `b`.
//
// Example: add(2, 3) -> 5
//
// Hint: the last line of a function, without a `;`, is the value it returns.
//
// Check: cargo test --bin q01

#![allow(dead_code, unused_variables, unused_imports)]

fn add(a: i32, b: i32) -> i32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q01
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-4, 4), 0);
    }
}
