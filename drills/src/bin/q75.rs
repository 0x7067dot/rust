// Question 75: Bank account
//
// Fill in the methods. `&self` borrows the account to read it and `&mut self`
// borrows it to change it. `withdraw` returns false and changes nothing if there
// isn't enough money.
//
// Example: deposit 50, withdraw 20 -> true, balance 30, withdraw 100 -> false
//
// Check: cargo test --bin q75

#![allow(dead_code, unused_variables, unused_imports)]

struct Account {
    balance: u32,
}

impl Account {
    fn balance(&self) -> u32 {
        todo!()
    }

    fn deposit(&mut self, amount: u32) {
        todo!()
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        todo!()
    }
}

fn main() {
    // Space to experiment. Run it with: cargo run --bin q75
}

// ---- Tests: no need to change anything below ----

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check() {
        let mut account = Account { balance: 0 };
        account.deposit(50);
        assert!(account.withdraw(20));
        assert_eq!(account.balance(), 30);
        assert!(!account.withdraw(100));
        assert_eq!(account.balance(), 30);
        assert!(account.withdraw(30));
        assert_eq!(account.balance(), 0);
    }
}
