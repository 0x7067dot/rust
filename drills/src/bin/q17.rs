// Question 17: Prime number
//
// Return true if n is prime: greater than 1 and divisible only by 1 and itself.
//
// Example: is_prime(7) -> true, is_prime(9) -> false
//
// Hint: try every divisor from 2 up to n - 1. `return false;` leaves the
// function as soon as you find one.
//
// Check: cargo test --bin q17

#![allow(dead_code, unused_variables, unused_imports)]

fn is_prime(n: u32) -> bool {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q17
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert!(is_prime(2));
        assert!(is_prime(7));
        assert!(is_prime(97));
        assert!(!is_prime(9));
        assert!(!is_prime(1));
        assert!(!is_prime(0));
    }
}
