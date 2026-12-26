// Question 77: Changing a vector while looping over it
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Add the double of every even number to the end of the vector. The loop is
// borrowing the vector, so you can't push to it inside the loop.
//
// Example: [1, 2, 4] becomes [1, 2, 4, 4, 8]
//
// Hint: collect the new numbers in a second vector, then add them after the loop
// with `.extend(...)`.
//
// Check: cargo test --bin q77

#![allow(dead_code, unused_variables, unused_imports)]

fn add_doubles(numbers: &mut Vec<i32>) {
    for n in numbers.iter() {
        if n % 2 == 0 {
            numbers.push(n * 2);
        }
    }
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q77
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut numbers = vec![1, 2, 4];
        add_doubles(&mut numbers);
        assert_eq!(numbers, vec![1, 2, 4, 4, 8]);
    }
}
