// Question 65: Double every number
//
// Double each number in place.
//
// Example: [1, 2, 3] becomes [2, 4, 6]
//
// Hint: `for n in numbers` over a `&mut [i32]` gives you a `&mut i32` each time.
// Use `*n` to change the number it points to.
//
// Check: cargo test --bin q65

#![allow(dead_code, unused_variables, unused_imports)]

fn double_all(numbers: &mut [i32]) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q65
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut numbers = vec![1, 2, 3];
        double_all(&mut numbers);
        assert_eq!(numbers, vec![2, 4, 6]);
    }
}
