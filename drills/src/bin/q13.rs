// Question 13: Factorial
//
// Multiply every number from 1 to n. The factorial of 0 is 1.
//
// Example: factorial(5) -> 120
//
// Think about it: why is the return type `u64` and not `u32`? Factorials
// grow fast: 13! no longer fits in a `u32`.
//
// Check: cargo test --bin q13

#![allow(dead_code, unused_variables, unused_imports)]

fn factorial(n: u64) -> u64 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q13
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(13), 6227020800);
    }
}
