// Question 39: Hot potato
//
// Players 1 to `players` stand in a queue. Each turn, the front player moves to
// the back, `passes` times. Then whoever is at the front is out. Repeat until
// one player is left and return that player. `players` is at least 1.
//
// Example: hot_potato(3, 1) -> 3
// (1 moves back, 2 is out; 3 moves back, 1 is out; 3 wins)
//
// Hint: a `VecDeque` is quick at both ends: `.push_back(x)` and `.pop_front()`,
// which returns an `Option`. `if let Some(p) = queue.pop_front()` unpacks it.
//
// Check: cargo test --bin q39

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::VecDeque;

fn hot_potato(players: u32, passes: u32) -> u32 {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q39
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(hot_potato(3, 1), 3);
        assert_eq!(hot_potato(1, 5), 1);
        assert_eq!(hot_potato(4, 0), 4);
        assert_eq!(hot_potato(5, 2), 4);
    }
}
