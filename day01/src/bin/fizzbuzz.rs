// Problem 4: FizzBuzz, checking divisibility by 3 and 5

fn fizz_buzz(n: i32) {
    if n % 3 == 0 && n % 5 == 0 {
        println!("FizzBuzz");
    } else if n % 3 == 0 {
        println!("Fizz");
    } else if n % 5 == 0 {
        println!("Buzz");
    } else {
        println!("{}", n);
    }
}

fn main() {
    for i in 1..=15 {
        fizz_buzz(i);
    }
}
