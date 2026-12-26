// Question 7: Largest of three
//
// Return the largest of three numbers. Use `if`, not the built-in `.max()`.
//
// Example: largest(4, 9, 2) -> 9
//
// Hint: start with `let mut best = a;` and compare it with the others.
//
// Check: cargo test --bin q07

#![allow(dead_code, unused_variables, unused_imports)]

fn largest(a: i32, b: i32, c: i32) -> i32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q07
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(largest(4, 9, 2), 9);
        assert_eq!(largest(8, 1, 2), 8);
        assert_eq!(largest(-5, -9, -1), -1);
        assert_eq!(largest(3, 3, 3), 3);
    }
}
