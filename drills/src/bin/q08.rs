// Question 8: Leap year
//
// A year is a leap year if it is divisible by 4, except that years divisible
// by 100 are not, unless they are also divisible by 400.
//
// Example: is_leap(2024) -> true, is_leap(1900) -> false
//
// Hint: combine conditions with `&&` (and) and `||` (or).
//
// Check: cargo test --bin q08

#![allow(dead_code, unused_variables, unused_imports)]

fn is_leap(year: u32) -> bool {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q08
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert!(is_leap(2024));
        assert!(is_leap(2000));
        assert!(!is_leap(1900));
        assert!(!is_leap(2023));
    }
}
