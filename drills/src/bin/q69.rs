// Question 69: Reading while writing
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Add a copy of the first number to the end and return the first number.
// `first` borrows from the vector, and the vector can't change while that borrow
// is still in use.
//
// Example: for [7, 8], repeat_first returns 7 and leaves [7, 8, 7]
//
// Hint: you don't need a reference here. An `i32` can simply be copied out.
// Think about it: `push` may move the whole vector to a new place in memory.
// Where would `first` point then?
//
// Check: cargo test --bin q69

#![allow(dead_code, unused_variables, unused_imports)]

fn repeat_first(numbers: &mut Vec<i32>) -> i32 {
    let first = &numbers[0];
    numbers.push(*first);
    *first
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q69
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut numbers = vec![7, 8];
        assert_eq!(repeat_first(&mut numbers), 7);
        assert_eq!(numbers, vec![7, 8, 7]);
    }
}
