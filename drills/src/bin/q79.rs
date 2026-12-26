// Question 79: Find a player to change
//
// Return a mutable reference to the player with this name, or `None`. The caller
// can then change that player directly.
//
// Example: if let Some(p) = find_player(&mut players, "Ana") { p.score += 10; }
//
// Hint: `for player in players` over a `&mut [Player]` gives you a `&mut Player`
// each time.
// Think about it: only `players` needs the lifetime `'a`, because the result
// borrows from it and not from `name`.
//
// Check: cargo test --bin q79

#![allow(dead_code, unused_variables, unused_imports)]

struct Player {
    name: String,
    score: u32,
}

fn find_player<'a>(players: &'a mut [Player], name: &str) -> Option<&'a mut Player> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q79
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut players = vec![
            Player {
                name: "Ana".to_string(),
                score: 5,
            },
            Player {
                name: "Bo".to_string(),
                score: 7,
            },
        ];
        if let Some(player) = find_player(&mut players, "Bo") {
            player.score += 10;
        }
        assert_eq!(players[0].score, 5);
        assert_eq!(players[1].score, 17);
        assert!(find_player(&mut players, "Cy").is_none());
    }
}
