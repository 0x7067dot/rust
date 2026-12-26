// Question 55: Sort into two piles
//
// Move each word into one of two vectors: words of up to 3 letters, and longer
// words. Return (short, long). No `.clone()`.
//
// Example: piles(["a", "rust", "is"]) -> (["a", "is"], ["rust"])
//
// Think about it: each word has exactly one owner, so it can only go in one pile.
//
// Check: cargo test --bin q55

#![allow(dead_code, unused_variables, unused_imports)]

fn piles(words: Vec<String>) -> (Vec<String>, Vec<String>) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q55
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let (short, long) = piles(vec!["a".to_string(), "rust".to_string(), "is".to_string()]);
        assert_eq!(short, vec!["a", "is"]);
        assert_eq!(long, vec!["rust"]);
    }
}
