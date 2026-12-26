// Question 21: Sum an array
//
// Add up the five numbers in an array. An array has a fixed size, which is part
// of its type: `[i32; 5]`.
//
// Example: sum([1, 2, 3, 4, 5]) -> 15
//
// Hint: `for n in numbers { ... }` visits each number.
//
// Check: cargo test --bin q21

#![allow(dead_code, unused_variables, unused_imports)]

fn sum(numbers: [i32; 5]) -> i32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q21
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(sum([1, 2, 3, 4, 5]), 15);
        assert_eq!(sum([-1, 1, 0, 0, 7]), 7);
    }
}
