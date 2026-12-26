// Question 16: First power of two above a limit
//
// Starting from 1, keep doubling until the number is greater than `limit`.
// Use `loop` and return the answer with `break value`.
//
// Example: power_above(20) -> 32
//
// Check: cargo test --bin q16

#![allow(dead_code, unused_variables, unused_imports)]

fn power_above(limit: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q16
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(power_above(20), 32);
        assert_eq!(power_above(32), 64);
        assert_eq!(power_above(0), 1);
    }
}
