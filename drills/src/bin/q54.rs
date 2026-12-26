// Question 54: Excite everyone
//
// Add "!" to every word and return them in the same order. No `.clone()`.
//
// Example: excite_all(["hi", "yo"]) -> ["hi!", "yo!"]
//
// Hint: `for mut word in words` gives you ownership of each word in turn.
//
// Check: cargo test --bin q54

#![allow(dead_code, unused_variables, unused_imports)]

fn excite_all(words: Vec<String>) -> Vec<String> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q54
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(
            excite_all(vec!["hi".to_string(), "yo".to_string()]),
            vec!["hi!", "yo!"]
        );
        assert!(excite_all(vec![]).is_empty());
    }
}
