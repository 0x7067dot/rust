// Question 60: Group the orders (part 3 finale)
//
// Group the items by customer, keeping the order of the items. No `.clone()`:
// every `String` should move from the orders into the result.
//
// Example: [Ana: tea, Bo: milk, Ana: cake] -> {"Ana": ["tea", "cake"], "Bo": ["milk"]}
//
// Check: cargo test --bin q60

#![allow(dead_code, unused_variables, unused_imports)]

use std::collections::HashMap;

struct Order {
    customer: String,
    item: String,
}

fn group_orders(orders: Vec<Order>) -> HashMap<String, Vec<String>> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q60
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let order = |customer: &str, item: &str| Order {
            customer: customer.to_string(),
            item: item.to_string(),
        };
        let groups = group_orders(vec![
            order("Ana", "tea"),
            order("Bo", "milk"),
            order("Ana", "cake"),
        ]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["Ana"], vec!["tea", "cake"]);
        assert_eq!(groups["Bo"], vec!["milk"]);
    }
}
