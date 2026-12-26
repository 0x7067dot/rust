// Question 14: Count the digits
//
// Count the digits in a number with a `while` loop.
//
// Example: count_digits(4072) -> 4
//
// Hint: `n / 10` removes the last digit. Parameters can't change by default,
// so copy it first: `let mut rest = n;`. Watch out for 0, which has one digit.
//
// Check: cargo test --bin q14

#![allow(dead_code, unused_variables, unused_imports)]

fn count_digits(n: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q14
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(count_digits(4072), 4);
        assert_eq!(count_digits(9), 1);
        assert_eq!(count_digits(10), 2);
        assert_eq!(count_digits(0), 1);
    }
}
