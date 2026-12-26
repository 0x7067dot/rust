// Question 22: Build a vector
//
// Return a vector holding the first n square numbers. Unlike an array, a `Vec`
// can grow.
//
// Example: squares(4) -> [1, 4, 9, 16]
//
// Hint: `let mut v = Vec::new();`, then `v.push(...)`.
//
// Check: cargo test --bin q22

#![allow(dead_code, unused_variables, unused_imports)]

fn squares(n: u32) -> Vec<u32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q22
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(squares(4), vec![1, 4, 9, 16]);
        assert_eq!(squares(0), Vec::<u32>::new());
    }
}
