// Question 18: Two dice
//
// You roll two dice, each numbered 1 to `sides`. In how many ways can they add
// up to `target`? (1, 3) and (3, 1) count as two different ways.
//
// Example: dice_ways(6, 4) -> 3   (1+3, 2+2, 3+1)
//
// Hint: put one `for` loop inside another.
//
// Check: cargo test --bin q18

#![allow(dead_code, unused_variables, unused_imports)]

fn dice_ways(sides: u32, target: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q18
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(dice_ways(6, 4), 3);
        assert_eq!(dice_ways(6, 7), 6);
        assert_eq!(dice_ways(6, 13), 0);
    }
}
