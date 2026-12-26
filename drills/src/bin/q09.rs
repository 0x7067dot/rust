// Question 9: Score to grade
//
// Turn a score into a grade using `match`:
// 90 and above 'A', 75 to 89 'B', 50 to 74 'C', below 50 'F'.
//
// Example: grade(80) -> 'B'
//
// Hint: a range works as a pattern, for example `75..=89 => 'B',`.
// A `char` uses single quotes.
//
// Check: cargo test --bin q09

#![allow(dead_code, unused_variables, unused_imports)]

fn grade(score: u32) -> char {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q09
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(grade(90), 'A');
        assert_eq!(grade(89), 'B');
        assert_eq!(grade(75), 'B');
        assert_eq!(grade(50), 'C');
        assert_eq!(grade(49), 'F');
    }
}
