// Question 64: Change it in place
//
// Add "!" to the end of a `String` that belongs to someone else. Return nothing.
// `&mut` is a borrow that is allowed to change the value.
//
// Example: if text is "hi", then after excite(&mut text) it is "hi!"
//
// Compare this with question 43: no ownership goes back and forth.
//
// Check: cargo test --bin q64

#![allow(dead_code, unused_variables, unused_imports)]

fn excite(text: &mut String) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q64
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut text = String::from("hi");
        excite(&mut text);
        excite(&mut text);
        assert_eq!(text, "hi!!");
    }
}
