// Question 31: Reverse text
//
// Return the text backwards as a new `String`.
//
// Example: reverse_text("rust") -> "tsur"
//
// `&str` is text you can look at but don't own. Part 4 explains the `&`.
// Hint: `for c in text.chars().rev()` visits the letters from the end. Start
// with `String::new()` and add letters with `.push(c)`.
//
// Check: cargo test --bin q31

#![allow(dead_code, unused_variables, unused_imports)]

fn reverse_text(text: &str) -> String {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q31
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(reverse_text("rust"), "tsur");
        assert_eq!(reverse_text("née"), "eén");
        assert_eq!(reverse_text(""), "");
    }
}
