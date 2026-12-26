// Question 58: Pizza builder
//
// A method that takes `self` owns the value, just like a function parameter. If
// it returns `Self`, calls can be chained. Fill in the three methods.
//
// Example: Pizza::new().topping("ham").topping("corn").describe()
//          -> "pizza with ham, corn"
//          Pizza::new().describe() -> "plain pizza"
//
// Hint: `self.toppings.join(", ")` joins the toppings into one `String`.
//
// Check: cargo test --bin q58

#![allow(dead_code, unused_variables, unused_imports)]

struct Pizza {
    toppings: Vec<String>,
}

impl Pizza {
    fn new() -> Self {
        todo!()
    }

    fn topping(self, name: &str) -> Self {
        todo!()
    }

    fn describe(self) -> String {
        todo!()
    }
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q58
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(
            Pizza::new().topping("ham").topping("corn").describe(),
            "pizza with ham, corn"
        );
        assert_eq!(Pizza::new().describe(), "plain pizza");
    }
}
