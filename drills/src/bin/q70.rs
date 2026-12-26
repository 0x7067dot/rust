// Question 70: Quiz: the borrowing rules
//
// The rule: at any moment you can have many `&` borrows, or one `&mut` borrow,
// but not both. For each snippet, decide whether it compiles and return your four
// answers. Each one starts with `let mut s = String::from("hi");`
//
// A.  let a = &s;      let b = &s;      println!("{a} {b}");
// B.  let a = &s;      let b = &mut s;  println!("{a} {b}");
// C.  let a = &s;      println!("{a}"); let b = &mut s;  b.push('!');
// D.  let a = &mut s;  s.push('?');     a.push('!');
//
// Check: cargo test --bin q70

#![allow(dead_code, unused_variables, unused_imports)]

fn answers() -> [bool; 4] {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q70
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(answers(), [true, false, true, false]);
    }
}
