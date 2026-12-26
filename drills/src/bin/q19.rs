// Question 19: Add without overflowing
//
// A `u8` holds 0 to 255. Add two of them, but return 255 if the real answer is
// too big. Do it by hand, without `saturating_add`.
//
// Example: capped_add(200, 100) -> 255
//
// Hint: `200u8 + 100u8` panics. Convert both to `u16` first with `as u16`,
// then convert back with `as u8` once you know the answer fits.
//
// Check: cargo test --bin q19

#![allow(dead_code, unused_variables, unused_imports)]

fn capped_add(a: u8, b: u8) -> u8 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q19
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(capped_add(200, 100), 255);
        assert_eq!(capped_add(10, 20), 30);
        assert_eq!(capped_add(255, 0), 255);
        assert_eq!(capped_add(255, 255), 255);
    }
}
