// Question 10: Days in a month
//
// Return the number of days in a month (1 to 12). February has 28 here.
// Return 0 for an invalid month.
//
// Example: days_in_month(4) -> 30
//
// Hint: `4 | 6 | 9 | 11 => 30,` matches any of the four.
//
// Check: cargo test --bin q10

#![allow(dead_code, unused_variables, unused_imports)]

fn days_in_month(month: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q10
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(days_in_month(1), 31);
        assert_eq!(days_in_month(2), 28);
        assert_eq!(days_in_month(4), 30);
        assert_eq!(days_in_month(12), 31);
        assert_eq!(days_in_month(0), 0);
        assert_eq!(days_in_month(13), 0);
    }
}
