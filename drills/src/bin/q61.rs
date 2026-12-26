// Question 61: Lend it instead
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// `length` takes ownership of the text, so `describe` can't use it afterwards.
// Change `length` to borrow the text, and lend it in the call. No `.clone()`.
//
// Example: describe("hello") -> "hello has 5 letters"
//
// Hint: use the parameter type `&str` (or `&String`) and call it with `&text`.
// Lending means the owner gets it back.
//
// Check: cargo test --bin q61

#![allow(dead_code, unused_variables, unused_imports)]

fn length(text: String) -> usize {
    text.len()
}

fn describe(text: String) -> String {
    let n = length(text);
    format!("{text} has {n} letters")
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q61
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(describe("hello".to_string()), "hello has 5 letters");
    }
}
