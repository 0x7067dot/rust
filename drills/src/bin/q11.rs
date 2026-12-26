// Question 11: Is it a vowel?
//
// Return true if the letter is a, e, i, o or u, in either case.
//
// Example: is_vowel('E') -> true
//
// Hint: `c.to_ascii_lowercase()` gives the lowercase letter.
//
// Check: cargo test --bin q11

#![allow(dead_code, unused_variables, unused_imports)]

fn is_vowel(c: char) -> bool {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q11
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert!(is_vowel('a'));
        assert!(is_vowel('E'));
        assert!(!is_vowel('z'));
        assert!(!is_vowel('7'));
    }
}
