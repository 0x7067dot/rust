// Question 6: Positive, negative or zero
//
// Return "positive", "negative" or "zero".
//
// Example: sign(-3) -> "negative"
//
// `&'static str` is the type of text written directly in your code, such as
// "zero". For now, read it as "returns fixed text".
//
// Check: cargo test --bin q06

#![allow(dead_code, unused_variables, unused_imports)]

fn sign(n: i32) -> &'static str {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q06
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(sign(5), "positive");
        assert_eq!(sign(-3), "negative");
        assert_eq!(sign(0), "zero");
    }
}
