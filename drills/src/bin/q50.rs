// Question 50: Quiz: who is dropped first?
//
// When an owner goes out of scope, its value is dropped (cleaned up). `Noisy`
// prints its name when that happens. Read `main` and return the four names in the
// order they are dropped, for example `["a", "b", "c", "d"]`.
//
// Decide first. Then check with `cargo test`, and see it happen with `cargo run`
// (same `--bin`).
//
// Hint: variables in the same scope are dropped in reverse order of creation.
// `drop(x)` drops x right away.
//
// Check: cargo test --bin q50

#![allow(dead_code, unused_variables, unused_imports)]

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let b = Noisy("b");
    {
        let _c = Noisy("c");
    }
    let _d = Noisy("d");
    drop(b);
}

fn answers() -> [&'static str; 4] {
    todo!()
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(answers(), ["c", "b", "d", "a"]);
    }
}
