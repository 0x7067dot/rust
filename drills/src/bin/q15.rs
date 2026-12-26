// Question 15: Reverse a number
//
// Reverse the digits of a number.
//
// Example: reverse(123) -> 321, reverse(120) -> 21
//
// Hint: `n % 10` is the last digit. To add a digit on the right of `result`,
// use `result * 10 + digit`.
//
// Check: cargo test --bin q15

#![allow(dead_code, unused_variables, unused_imports)]

fn reverse(n: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q15
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(reverse(123), 321);
        assert_eq!(reverse(120), 21);
        assert_eq!(reverse(7), 7);
        assert_eq!(reverse(0), 0);
    }
}
