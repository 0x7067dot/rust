// Question 51: Happy birthday
//
// A struct owns its fields. Take ownership of a `User`, add 1 to the age, and
// return the same user.
//
// Example: birthday(User { name: "Sam", age: 20 }) -> User { name: "Sam", age: 21 }
//
// Check: cargo test --bin q51

#![allow(dead_code, unused_variables, unused_imports)]

#[derive(Debug, PartialEq)]
struct User {
    name: String,
    age: u32,
}

fn birthday(user: User) -> User {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q51
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let user = birthday(User {
            name: "Sam".to_string(),
            age: 20,
        });
        assert_eq!(
            user,
            User {
                name: "Sam".to_string(),
                age: 21
            }
        );
    }
}
