// Question 12: Sum from 1 to n
//
// Add up every number from 1 to n with a `for` loop.
//
// Example: sum_to(4) -> 10   (1 + 2 + 3 + 4)
//
// Check: cargo test --bin q12

#![allow(dead_code, unused_variables, unused_imports)]

fn sum_to(n: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q12
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(sum_to(4), 10);
        assert_eq!(sum_to(100), 5050);
        assert_eq!(sum_to(0), 0);
    }
}
