// Question 46: Moved into a function
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// `wrap` takes ownership of the name, so `name` can't be used afterwards.
// Fix `label` without `.clone()` and without changing `wrap`.
//
// Example: label("Sam") -> ("[Sam]", 3)
//
// Check: cargo test --bin q46

#![allow(dead_code, unused_variables, unused_imports)]

fn wrap(text: String) -> String {
    format!("[{text}]")
}

fn label(name: String) -> (String, usize) {
    let wrapped = wrap(name);
    let length = name.len();
    (wrapped, length)
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q46
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(label("Sam".to_string()), ("[Sam]".to_string(), 3));
    }
}
