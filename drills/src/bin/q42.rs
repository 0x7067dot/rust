// Question 42: Quiz: copy or move?
//
// For each snippet, decide whether it compiles. Return your four answers, for
// example `[true, true, false, false]`. Decide before you run anything!
//
// A.  let a = 5;                    let b = a;   println!("{a} {b}");
// B.  let a = String::from("hi");   let b = a;   println!("{a} {b}");
// C.  let a = vec![1, 2];           let b = a;   println!("{b:?}");
// D.  let a = (1, true);            let b = a;   println!("{a:?} {b:?}");
//
// Hint: simple fixed-size values (numbers, bool, char, and tuples of them) are
// copied. `String` and `Vec` are moved. Using the new name is always fine.
//
// Check: cargo test --bin q42

#![allow(dead_code, unused_variables, unused_imports)]

fn answers() -> [bool; 4] {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q42
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(answers(), [true, false, true, true]);
    }
}
