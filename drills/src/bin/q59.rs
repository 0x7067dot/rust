// Question 59: Merge two stock lists
//
// Combine two stock lists into one. If an item is in both, add the amounts.
// No `.clone()`.
//
// Example: merge({"pen": 2}, {"pen": 3, "cup": 1}) -> {"pen": 5, "cup": 1}
//
// Hint: keep the first map and move everything from the second into it.
// `for (item, amount) in b` gives you ownership of each key.
//
// Check: cargo test --bin q59

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

fn merge(a: HashMap<String, u32>, b: HashMap<String, u32>) -> HashMap<String, u32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q59
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let a = HashMap::from([("pen".to_string(), 2)]);
        let b = HashMap::from([("pen".to_string(), 3), ("cup".to_string(), 1)]);
        let merged = merge(a, b);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged["pen"], 5);
        assert_eq!(merged["cup"], 1);
    }
}
