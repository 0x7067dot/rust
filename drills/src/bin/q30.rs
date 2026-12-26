// Question 30: Row totals
//
// A grid is a vector of rows, and each row is a vector of numbers. Return the
// total of each row.
//
// Example: row_totals(vec![vec![1, 2], vec![3, 4]]) -> [3, 7]
//
// Check: cargo test --bin q30

#![allow(dead_code, unused_variables, unused_imports)]

fn row_totals(grid: Vec<Vec<i32>>) -> Vec<i32> {
    todo!()
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q30
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        assert_eq!(row_totals(vec![vec![1, 2], vec![3, 4]]), vec![3, 7]);
        assert_eq!(row_totals(vec![vec![], vec![5]]), vec![0, 5]);
    }
}
