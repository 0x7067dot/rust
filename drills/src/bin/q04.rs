// Question 4: Average of two integers
//
// Return the exact average of two whole numbers, including any decimal part.
//
// Example: average(1, 2) -> 1.5
//
// Hint: dividing two integers drops the decimals (3 / 2 is 1). Convert with
// `as f64` before dividing.
//
// Check: cargo test --bin q04

#![allow(dead_code, unused_variables, unused_imports)]

fn average(a: i32, b: i32) -> f64 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q04
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(average(1, 2), 1.5);
        assert_eq!(average(10, 20), 15.0);
        assert_eq!(average(-1, 0), -0.5);
    }
}
