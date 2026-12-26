// Question 76: The longer text
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return the longer of two texts, or `a` if they are equally long. The compiler
// can't tell whether the result borrows from `a` or from `b`, so you have to say
// how long it stays valid.
//
// Example: longer("rust", "go") -> "rust"
//
// Hint: name a lifetime with `<'a>` after the function name and add it to all
// three references: `&'a str`. It means "the result is valid only while both
// inputs are".
//
// Check: cargo test --bin q76

#![allow(dead_code, unused_variables, unused_imports)]

fn longer(a: &str, b: &str) -> &str {
    if b.len() > a.len() { b } else { a }
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q76
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(longer("rust", "go"), "rust");
        assert_eq!(longer("c", "zig"), "zig");
        assert_eq!(longer("ab", "cd"), "ab");
    }
}
