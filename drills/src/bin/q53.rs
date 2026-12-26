// Question 53: Take one item out of a vector
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return the first name. Indexing can't move a `String` out, because that would
// leave a hole in the vector. Fix it without `.clone()`. The vector is never
// empty here.
//
// Example: first_name(["Ana", "Bo"]) -> "Ana"
//
// Hint: `.remove(0)` takes the item out and closes the gap.
//
// Check: cargo test --bin q53

#![allow(dead_code, unused_variables, unused_imports)]

fn first_name(names: Vec<String>) -> String {
    names[0]
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q53
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(first_name(vec!["Ana".to_string(), "Bo".to_string()]), "Ana");
        assert_eq!(first_name(vec!["Ana".to_string()]), "Ana");
    }
}
