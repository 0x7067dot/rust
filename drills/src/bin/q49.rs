// Question 49: Moved in only one branch
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// If `done` is true, return the archived note. Otherwise return the note as it
// is. The compiler complains because the note *might* have moved. Fix it without
// `.clone()`.
//
// Example: finish("milk", true) -> "archived: milk", finish("milk", false) -> "milk"
//
// Hint: make each branch of the `if` give back a value.
//
// Check: cargo test --bin q49

#![allow(dead_code, unused_variables, unused_imports)]

fn archive(note: String) -> String {
    format!("archived: {note}")
}

fn finish(note: String, done: bool) -> String {
    if done {
        archive(note);
    }
    note
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q49
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(finish("milk".to_string(), true), "archived: milk");
        assert_eq!(finish("milk".to_string(), false), "milk");
    }
}
