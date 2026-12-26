// Question 44: Move into a vector
//
// Add `name` to the end of `names` and return the vector. Pushing a `String`
// moves it into the vector, so the vector becomes its owner.
//
// Example: add_name(["Ana"], "Bo") -> ["Ana", "Bo"]
//
// Check: cargo test --bin q44

#![allow(dead_code, unused_variables, unused_imports)]

fn add_name(names: Vec<String>, name: String) -> Vec<String> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q44
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(
            add_name(vec!["Ana".to_string()], "Bo".to_string()),
            vec!["Ana", "Bo"]
        );
        assert_eq!(add_name(vec![], "Bo".to_string()), vec!["Bo"]);
    }
}
