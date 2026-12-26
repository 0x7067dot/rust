// Question 57: Leave the seat
//
// The guest leaves. Return the seat, now empty, and the guest who was in it (if
// any). No `.clone()`.
//
// Example: leave(Seat { number: 4, guest: Some("Ana") })
//          -> (Seat { number: 4, guest: None }, Some("Ana"))
//
// Hint: `.take()` on an `Option` moves the value out and leaves `None` behind.
//
// Check: cargo test --bin q57

#![allow(dead_code, unused_variables, unused_imports)]

#[derive(Debug, PartialEq)]
struct Seat {
    number: u32,
    guest: Option<String>,
}

fn leave(seat: Seat) -> (Seat, Option<String>) {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q57
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let (seat, guest) = leave(Seat {
            number: 4,
            guest: Some("Ana".to_string()),
        });
        assert_eq!(
            seat,
            Seat {
                number: 4,
                guest: None
            }
        );
        assert_eq!(guest, Some("Ana".to_string()));
        let (seat, guest) = leave(Seat {
            number: 5,
            guest: None,
        });
        assert_eq!(
            seat,
            Seat {
                number: 5,
                guest: None
            }
        );
        assert_eq!(guest, None);
    }
}
