# Solutions, part 4: Ownership and borrowing

Try the question first. There is usually more than one good answer.

## 61. Lend it instead

```rust
fn length(text: &str) -> usize {
    text.len()
}

fn describe(text: String) -> String {
    let n = length(&text);
    format!("{text} has {n} letters")
}
```

## 62. Sum without taking

```rust
fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += *n;
    }
    total
}
```

## 63. Count the long words

```rust
fn count_long(words: &[String], min: usize) -> usize {
    let mut count = 0;
    for word in words {
        if word.len() >= min {
            count += 1;
        }
    }
    count
}
```

## 64. Change it in place

```rust
fn excite(text: &mut String) {
    text.push('!');
}
```

## 65. Double every number

```rust
fn double_all(numbers: &mut [i32]) {
    for n in numbers {
        *n *= 2;
    }
}
```

## 66. The missing mut

```rust
fn add_milk(list: &mut Vec<String>) {
    list.push("milk".to_string());
}

fn shopping() -> Vec<String> {
    let mut list = vec!["bread".to_string()];
    add_milk(&mut list);
    list
}
```

## 67. Swap two numbers

```rust
fn swap(a: &mut i32, b: &mut i32) {
    let old_a = *a;
    *a = *b;
    *b = old_a;
}
```

## 68. Two writers at once

```rust
fn greeting() -> String {
    let mut text = String::new();
    let first = &mut text;
    first.push_str("hello");
    let second = &mut text;
    second.push_str(" world");
    text
}
```

## 69. Reading while writing

```rust
fn repeat_first(numbers: &mut Vec<i32>) -> i32 {
    let first = numbers[0];
    numbers.push(first);
    first
}
```

## 70. Quiz: the borrowing rules

```rust
fn answers() -> [bool; 4] {
    // A: many readers are fine.
    // B: `a` is still used after `b` starts changing things.
    // C: the last use of `a` comes before `b`, so they don't overlap.
    // D: `s` is used directly while `a` still has it borrowed.
    [true, false, true, false]
}
```

## 71. First word

```rust
fn first_word(text: &str) -> &str {
    for word in text.split_whitespace() {
        return word;
    }
    ""
}
```

## 72. A reference to nothing

```rust
fn make_name() -> String {
    let name = String::from("Ferris");
    name
}
```

## 73. Trim the ends

```rust
fn middle(numbers: &[i32]) -> &[i32] {
    if numbers.len() < 2 {
        return &[];
    }
    &numbers[1..numbers.len() - 1]
}
```

## 74. Borrow the largest

```rust
fn largest(numbers: &[i32]) -> Option<&i32> {
    if numbers.is_empty() {
        return None;
    }
    let mut best = &numbers[0];
    for n in numbers {
        if *n > *best {
            best = n;
        }
    }
    Some(best)
}
```

## 75. Bank account

```rust
struct Account {
    balance: u32,
}

impl Account {
    fn balance(&self) -> u32 {
        self.balance
    }

    fn deposit(&mut self, amount: u32) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: u32) -> bool {
        if amount > self.balance {
            return false;
        }
        self.balance -= amount;
        true
    }
}
```

## 76. The longer text

```rust
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if b.len() > a.len() { b } else { a }
}
```

## 77. Changing a vector while looping over it

```rust
fn add_doubles(numbers: &mut Vec<i32>) {
    let mut doubles = Vec::new();
    for n in numbers.iter() {
        if n % 2 == 0 {
            doubles.push(n * 2);
        }
    }
    numbers.extend(doubles);
}
```

## 78. Count words by borrowing

```rust
use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}
```

## 79. Find a player to change

```rust
struct Player {
    name: String,
    score: u32,
}

fn find_player<'a>(players: &'a mut [Player], name: &str) -> Option<&'a mut Player> {
    for player in players {
        if player.name == name {
            return Some(player);
        }
    }
    None
}
```

## 80. Library (part 4 finale)

```rust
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
        self.books.push(Book { title, lent: false });
    }

    fn lend(&mut self, title: &str) -> bool {
        for book in &mut self.books {
            if book.title == title && !book.lent {
                book.lent = true;
                return true;
            }
        }
        false
    }

    fn available(&self) -> Vec<&str> {
        let mut titles = Vec::new();
        for book in &self.books {
            if !book.lent {
                titles.push(book.title.as_str());
            }
        }
        titles
    }

    fn close(self) -> Vec<String> {
        let mut titles = Vec::new();
        for book in self.books {
            titles.push(book.title);
        }
        titles
    }
}
```
