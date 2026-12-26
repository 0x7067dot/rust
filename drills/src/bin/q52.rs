// Question 52: Take a struct apart
//
// THIS FILE DOES NOT COMPILE ON PURPOSE. Read the error, then fix the code.
//
// Return the user's name and email. After `name` has moved out, the user is
// incomplete, so it can't be passed to `take_email`. Fix `split` without
// `.clone()`. You no longer need `take_email`.
//
// Example: split(User { name: "Sam", email: "s@x.com" }) -> ("Sam", "s@x.com")
//
// Hint: `let User { name, email } = user;` moves out all the fields at once.
//
// Check: cargo test --bin q52

#![allow(dead_code, unused_variables, unused_imports)]

struct User {
    name: String,
    email: String,
}

fn take_email(user: User) -> String {
    user.email
}

fn split(user: User) -> (String, String) {
    let name = user.name;
    let email = take_email(user);
    (name, email)
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q52
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let user = User {
            name: "Sam".to_string(),
            email: "s@x.com".to_string(),
        };
        assert_eq!(split(user), ("Sam".to_string(), "s@x.com".to_string()));
    }
}
