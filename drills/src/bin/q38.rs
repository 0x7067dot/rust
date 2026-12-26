// Question 38: Group words by length
//
// Group words by how long they are. A `BTreeMap` works like a `HashMap` but keeps
// its keys sorted.
//
// Example: group_by_length("to be or not") -> {2: ["to", "be", "or"], 3: ["not"]}
//
// Hint: `.entry(length).or_insert(Vec::new())` gives you the vector for that
// length, ready for `.push(...)`. Turn a `&str` into a `String` with
// `.to_string()`.
//
// Check: cargo test --bin q38

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::BTreeMap;

fn group_by_length(sentence: &str) -> BTreeMap<usize, Vec<String>> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q38
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let groups = group_by_length("to be or not");
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[&2], vec!["to", "be", "or"]);
        assert_eq!(groups[&3], vec!["not"]);
        assert!(group_by_length("").is_empty());
    }
}
