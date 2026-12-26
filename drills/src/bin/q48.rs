// Question 48: The loop ate my vector
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return (total, how many numbers). `for n in numbers` takes ownership of the
// whole vector, so it is gone after the loop. Fix it without `.clone()`.
//
// Example: total_and_count(vec![4, 6]) -> (10, 2)
//
// Check: cargo test --bin q48

#![allow(dead_code, unused_variables, unused_imports)]

fn total_and_count(numbers: Vec<i32>) -> (i32, usize) {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    (total, numbers.len())
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q48
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(total_and_count(vec![4, 6]), (10, 2));
        assert_eq!(total_and_count(vec![]), (0, 0));
    }
}
