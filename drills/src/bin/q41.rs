// Question 41: Two copies
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return the same text twice. The code tries to use `first` after it has moved.
//
// Assigning a `String` to another variable moves it: the old name stops working.
//
// Hint: `.clone()` makes a second, independent `String`.
//
// Check: cargo test --bin q41

#![allow(dead_code, unused_variables, unused_imports)]

fn two_copies() -> (String, String) {
    let first = String::from("rust");
    let second = first;
    (first, second)
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q41
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(two_copies(), ("rust".to_string(), "rust".to_string()));
    }
}
