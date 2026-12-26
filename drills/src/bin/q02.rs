// Question 2: Area of a rectangle
//
// Return the area of a rectangle. Store it in a variable called `area` first,
// then return that variable.
//
// Example: area(3, 4) -> 12
//
// Check: cargo test --bin q02

#![allow(dead_code, unused_variables, unused_imports)]

fn area(width: u32, height: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q02
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(area(3, 4), 12);
        assert_eq!(area(7, 0), 0);
    }
}
