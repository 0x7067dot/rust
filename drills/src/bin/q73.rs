// Question 73: Trim the ends
//
// Return a slice without the first and last numbers. If there are fewer than two
// numbers, return an empty slice. Nothing is copied.
//
// Example: middle(&[1, 2, 3, 4]) -> [2, 3]
//
// Hint: `&numbers[1..3]` borrows the items at index 1 and 2. `&[]` is an empty
// slice.
//
// Check: cargo test --bin q73

#![allow(dead_code, unused_variables, unused_imports)]

fn middle(numbers: &[i32]) -> &[i32] {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q73
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let empty: &[i32] = &[];
        assert_eq!(middle(&[1, 2, 3, 4]), &[2, 3]);
        assert_eq!(middle(&[1, 2]), empty);
        assert_eq!(middle(&[1]), empty);
        assert_eq!(middle(&[]), empty);
    }
}
