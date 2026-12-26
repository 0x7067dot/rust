// Question 62: Sum without taking
//
// Add up borrowed numbers. `&[i32]` is a slice: a borrowed view of numbers owned
// by someone else, such as a `Vec`.
//
// Example: sum(&[1, 2, 3]) -> 6
//
// Hint: looping over a borrowed slice gives you references (`&i32`). `*n` is the
// number itself, though `total += n` works too.
//
// Check: cargo test --bin q62

#![allow(dead_code, unused_variables, unused_imports)]

fn sum(numbers: &[i32]) -> i32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q62
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let numbers = vec![1, 2, 3];
        assert_eq!(sum(&numbers), 6);
        assert_eq!(sum(&numbers), 6, "numbers is still usable after lending it");
        assert_eq!(sum(&[]), 0);
    }
}
