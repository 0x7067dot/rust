// Question 3: Celsius to Fahrenheit
//
// Convert a temperature: multiply by 9, divide by 5, add 32.
//
// Example: to_fahrenheit(100.0) -> 212.0
//
// Hint: `f64` numbers need a decimal point. Write `9.0`, not `9`.
//
// Check: cargo test --bin q03

#![allow(dead_code, unused_variables, unused_imports)]

fn to_fahrenheit(celsius: f64) -> f64 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q03
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(to_fahrenheit(100.0), 212.0);
        assert_eq!(to_fahrenheit(0.0), 32.0);
        assert_eq!(to_fahrenheit(-40.0), -40.0);
    }
}
