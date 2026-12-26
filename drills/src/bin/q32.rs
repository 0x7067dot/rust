// Question 32: Longest word length
//
// Return the length of the longest word in a sentence, or 0 if there are no
// words.
//
// Example: longest_word("I like rust programs") -> 8
//
// Hint: `for word in sentence.split_whitespace()`. For plain English letters,
// `word.len()` is the number of letters.
//
// Check: cargo test --bin q32

#![allow(dead_code, unused_variables, unused_imports)]

fn longest_word(sentence: &str) -> usize {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q32
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(longest_word("I like rust programs"), 8);
        assert_eq!(longest_word("hello"), 5);
        assert_eq!(longest_word("   "), 0);
    }
}
