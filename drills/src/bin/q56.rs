// Question 56: Unwrap an owned Option
//
// Return the nickname if there is one, otherwise the name. No `.clone()`.
//
// Example: display_name("Samuel", Some("Sam")) -> "Sam"
//          display_name("Samuel", None) -> "Samuel"
//
// Hint: `match nickname { Some(nick) => ..., None => ... }` moves the text out of
// the `Option`.
//
// Check: cargo test --bin q56

#![allow(dead_code, unused_variables, unused_imports)]

fn display_name(name: String, nickname: Option<String>) -> String {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q56
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(
            display_name("Samuel".to_string(), Some("Sam".to_string())),
            "Sam"
        );
        assert_eq!(display_name("Samuel".to_string(), None), "Samuel");
    }
}
