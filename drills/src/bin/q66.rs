// Question 66: The missing mut
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// `add_milk` needs to change the list, but `shopping` lends it read-only.
// Fix `shopping`. When the first error is gone, a second one may appear.
//
// Example: shopping() -> ["bread", "milk"]
//
// Hint: to lend something for changing, the owner must be `mut` and the borrow
// must be `&mut`.
//
// Check: cargo test --bin q66

#![allow(dead_code, unused_variables, unused_imports)]

fn add_milk(list: &mut Vec<String>) {
    list.push("milk".to_string());
}

fn shopping() -> Vec<String> {
    let list = vec!["bread".to_string()];
    add_milk(&list);
    list
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q66
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(shopping(), vec!["bread", "milk"]);
    }
}
