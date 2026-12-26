// Problem 2: a name that never changes and an age that does

fn main() {
    let name = "Sam";
    let mut age = 20;
    println!("{} is {} years old", name, age);

    age += 1;
    println!("{} is {} years old", name, age);
}
