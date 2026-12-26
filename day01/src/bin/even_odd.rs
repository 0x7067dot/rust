// Problem 3: say whether each number from 1 to 5 is even or odd

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    for i in 1..=5 {
        if is_even(i) {
            println!("{} is even", i);
        } else {
            println!("{} is odd", i);
        }
    }
}
