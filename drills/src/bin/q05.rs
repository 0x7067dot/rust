// Question 5: Minutes to hours and minutes
//
// Split a number of minutes into (hours, leftover minutes).
//
// Example: split_minutes(135) -> (2, 15)
//
// Hint: `/` gives the whole part and `%` gives the remainder. A tuple is
// written `(first, second)`.
//
// Check: cargo test --bin q05

#![allow(dead_code, unused_variables, unused_imports)]

fn split_minutes(total: u32) -> (u32, u32) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q05
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(split_minutes(135), (2, 15));
        assert_eq!(split_minutes(59), (0, 59));
        assert_eq!(split_minutes(120), (2, 0));
    }
}
