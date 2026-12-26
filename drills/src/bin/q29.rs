// Question 29: Undo
//
// Use a vector as a stack. Go through `actions`: 0 means "undo" (remove the most
// recent number, if there is one) and any other number is added.
// Return what is left.
//
// Example: undo(vec![5, 8, 0, 3]) -> [5, 3]
//
// Check: cargo test --bin q29

#![allow(dead_code, unused_variables, unused_imports)]

fn undo(actions: Vec<i32>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q29
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(undo(vec![5, 8, 0, 3]), vec![5, 3]);
        assert_eq!(undo(vec![0, 1]), vec![1]);
        assert_eq!(undo(vec![1, 2, 0, 0, 0]), Vec::<i32>::new());
    }
}
