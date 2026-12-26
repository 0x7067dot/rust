// Question 47: Moved in a loop
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return a vector with `word` repeated `times` times. The first trip round the
// loop moves `word` away, so there is nothing left for the second.
//
// Example: repeat("ha", 3) -> ["ha", "ha", "ha"]
//
// Think about it: here a clone is right, because you really do need several
// separate `String`s.
//
// Check: cargo test --bin q47

#![allow(dead_code, unused_variables, unused_imports)]

fn repeat(word: String, times: usize) -> Vec<String> {
    let mut words = Vec::new();
    for _ in 0..times {
        words.push(word);
    }
    words
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q47
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(repeat("ha".to_string(), 3), vec!["ha", "ha", "ha"]);
        assert!(repeat("ha".to_string(), 0).is_empty());
    }
}
