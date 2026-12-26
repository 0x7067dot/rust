// Question 67: Swap two numbers
//
// Swap the values behind two mutable references. Don't use `std::mem::swap`.
//
// Example: if a is 1 and b is 2, then after swap(&mut a, &mut b) a is 2 and b is 1
//
// Hint: save one of the values in a variable first.
//
// Check: cargo test --bin q67

#![allow(dead_code, unused_variables, unused_imports)]

fn swap(a: &mut i32, b: &mut i32) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q67
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut a = 1;
        let mut b = 2;
        swap(&mut a, &mut b);
        assert_eq!((a, b), (2, 1));
    }
}
