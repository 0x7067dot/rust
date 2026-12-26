# Solutions, part 3: Ownership

Try the question first. There is usually more than one good answer.

## 41. Two copies

```rust
fn two_copies() -> (String, String) {
    let first = String::from("rust");
    let second = first.clone();
    (first, second)
}
```

## 42. Quiz: copy or move?

```rust
fn answers() -> [bool; 4] {
    // B fails: `a` was moved into `b`, then used.
    [true, false, true, true]
}
```

## 43. Take it and give it back

```rust
fn excite(mut text: String) -> String {
    text.push('!');
    text
}
```

## 44. Move into a vector

```rust
fn add_name(mut names: Vec<String>, name: String) -> Vec<String> {
    names.push(name);
    names
}
```

## 45. Return the text and its length

```rust
fn with_length(text: String) -> (String, usize) {
    let length = text.len();
    (text, length)
}
```

## 46. Moved into a function

```rust
fn wrap(text: String) -> String {
    format!("[{text}]")
}

fn label(name: String) -> (String, usize) {
    let length = name.len();
    let wrapped = wrap(name);
    (wrapped, length)
}
```

## 47. Moved in a loop

```rust
fn repeat(word: String, times: usize) -> Vec<String> {
    let mut words = Vec::new();
    for _ in 0..times {
        words.push(word.clone());
    }
    words
}
```

## 48. The loop ate my vector

```rust
fn total_and_count(numbers: Vec<i32>) -> (i32, usize) {
    let count = numbers.len();
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    (total, count)
}
```

## 49. Moved in only one branch

```rust
fn archive(note: String) -> String {
    format!("archived: {note}")
}

fn finish(note: String, done: bool) -> String {
    if done {
        archive(note)
    } else {
        note
    }
}
```

## 50. Quiz: who is dropped first?

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    let b = Noisy("b");
    {
        let _c = Noisy("c");
    }
    let _d = Noisy("d");
    drop(b);
}

fn answers() -> [&'static str; 4] {
    // c: its inner block ends first. b: dropped by hand.
    // Then main ends: d before a, the reverse of creation.
    ["c", "b", "d", "a"]
}
```

## 51. Happy birthday

```rust
#[derive(Debug, PartialEq)]
struct User {
    name: String,
    age: u32,
}

fn birthday(mut user: User) -> User {
    user.age += 1;
    user
}
```

## 52. Take a struct apart

```rust
struct User {
    name: String,
    email: String,
}

fn split(user: User) -> (String, String) {
    let User { name, email } = user;
    (name, email)
}
```

## 53. Take one item out of a vector

```rust
fn first_name(mut names: Vec<String>) -> String {
    names.remove(0)
}
```

## 54. Excite everyone

```rust
fn excite_all(words: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    for mut word in words {
        word.push('!');
        result.push(word);
    }
    result
}
```

## 55. Sort into two piles

```rust
fn piles(words: Vec<String>) -> (Vec<String>, Vec<String>) {
    let mut short = Vec::new();
    let mut long = Vec::new();
    for word in words {
        if word.len() <= 3 {
            short.push(word);
        } else {
            long.push(word);
        }
    }
    (short, long)
}
```

## 56. Unwrap an owned Option

```rust
fn display_name(name: String, nickname: Option<String>) -> String {
    match nickname {
        Some(nick) => nick,
        None => name,
    }
}
```

## 57. Leave the seat

```rust
#[derive(Debug, PartialEq)]
struct Seat {
    number: u32,
    guest: Option<String>,
}

fn leave(mut seat: Seat) -> (Seat, Option<String>) {
    let guest = seat.guest.take();
    (seat, guest)
}
```

## 58. Pizza builder

```rust
struct Pizza {
    toppings: Vec<String>,
}

impl Pizza {
    fn new() -> Self {
        Pizza { toppings: Vec::new() }
    }

    fn topping(mut self, name: &str) -> Self {
        self.toppings.push(name.to_string());
        self
    }

    fn describe(self) -> String {
        if self.toppings.is_empty() {
            "plain pizza".to_string()
        } else {
            format!("pizza with {}", self.toppings.join(", "))
        }
    }
}
```

## 59. Merge two stock lists

```rust
use std::collections::HashMap;

fn merge(mut a: HashMap<String, u32>, b: HashMap<String, u32>) -> HashMap<String, u32> {
    for (item, amount) in b {
        *a.entry(item).or_insert(0) += amount;
    }
    a
}
```

## 60. Group the orders (part 3 finale)

```rust
use std::collections::HashMap;

struct Order {
    customer: String,
    item: String,
}

fn group_orders(orders: Vec<Order>) -> HashMap<String, Vec<String>> {
    let mut groups = HashMap::new();
    for order in orders {
        groups
            .entry(order.customer)
            .or_insert(Vec::new())
            .push(order.item);
    }
    groups
}
```
