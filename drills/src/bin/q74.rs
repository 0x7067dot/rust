// Question 74: Borrow the largest
//
// Return a reference to the largest number, or `None` if there are no numbers.
// Write the loop yourself.
//
// Example: largest(&[3, 9, 2]) -> Some(&9)
//
// Hint: `let mut best = &numbers[0];` is a reference you can point at a
// different number later. Compare the numbers with `*n > *best`.
//
// Check: cargo test --bin q74

#![allow(dead_code, unused_variables, unused_imports)]

fn largest(numbers: &[i32]) -> Option<&i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q74
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest(&[-3, -9]), Some(&-3));
        assert_eq!(largest(&[]), None);
    }
}
