// Question 20: Calculator (part 1 finale)
//
// Apply the operator '+', '-', '*' or '/' to two numbers.
// Return `None` for an unknown operator or a division by zero.
//
// Example: calculate(6, '*', 7) -> Some(42), calculate(1, '/', 0) -> None
//
// `Option<i32>` means "maybe an i32": either `Some(42)` or `None`.
// Hint: use `match op`.
//
// Check: cargo test --bin q20

#![allow(dead_code, unused_variables, unused_imports)]

fn calculate(a: i32, op: char, b: i32) -> Option<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q20
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(calculate(6, '*', 7), Some(42));
        assert_eq!(calculate(6, '+', 7), Some(13));
        assert_eq!(calculate(6, '-', 7), Some(-1));
        assert_eq!(calculate(9, '/', 2), Some(4));
        assert_eq!(calculate(1, '/', 0), None);
        assert_eq!(calculate(1, '?', 2), None);
    }
}
