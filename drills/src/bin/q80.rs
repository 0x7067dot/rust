// Question 80: Library (part 4 finale)
//
// Build a small library. For each method, notice whether it borrows the library
// (`&self`), changes it (`&mut self`) or consumes it (`self`).
//
// - add: takes ownership of a title and stores it as available
// - lend: marks an available book as lent and returns true; returns false if the
//   title isn't there or is already lent
// - available: borrows the titles that aren't lent, in the order they were added
// - close: consumes the library and returns every title, without `.clone()`
//
// Check: cargo test --bin q80

#![allow(dead_code, unused_variables, unused_imports)]

struct Book {
    title: String,
    lent: bool,
}

struct Library {
    books: Vec<Book>,
}

impl Library {
    fn new() -> Self {
        Library { books: Vec::new() }
    }

    fn add(&mut self, title: String) {
        todo!()
    }

    fn lend(&mut self, title: &str) -> bool {
        todo!()
    }

    fn available(&self) -> Vec<&str> {
        todo!()
    }

    fn close(self) -> Vec<String> {
        todo!()
    }
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q80
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut library = Library::new();
        library.add("Dune".to_string());
        library.add("Emma".to_string());
        assert_eq!(library.available(), vec!["Dune", "Emma"]);
        assert!(library.lend("Dune"));
        assert!(!library.lend("Dune"));
        assert!(!library.lend("Ulysses"));
        assert_eq!(library.available(), vec!["Emma"]);
        assert_eq!(library.close(), vec!["Dune", "Emma"]);
    }
}
