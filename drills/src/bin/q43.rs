// Question 43: Take it and give it back
//
// Take ownership of a `String`, add "!" to the end, and return it.
// Change the text you were given instead of creating a new `String`.
//
// Example: excite("hi") -> "hi!"
//
// Hint: you own `text`, so you may change it: write `mut text: String` in the
// parameter list, then use `.push('!')`.
//
// Check: cargo test --bin q43

#![allow(dead_code, unused_variables, unused_imports)]

fn excite(text: String) -> String {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q43
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(excite("hi".to_string()), "hi!");
        assert_eq!(excite(String::new()), "!");
    }
}
