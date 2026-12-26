# Solutions, part 2: Collections

Try the question first. There is usually more than one good answer.

## 21. Sum an array

```rust
fn sum(numbers: [i32; 5]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}
```

## 22. Build a vector

```rust
fn squares(n: u32) -> Vec<u32> {
    let mut result = Vec::new();
    for i in 1..=n {
        result.push(i * i);
    }
    result
}
```

## 23. First and last

```rust
fn ends(numbers: Vec<i32>) -> (i32, i32) {
    (numbers[0], numbers[numbers.len() - 1])
}
```

## 24. Keep the even numbers

```rust
fn evens(numbers: Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    for n in numbers {
        if n % 2 == 0 {
            result.push(n);
        }
    }
    result
}
```

## 25. Count a number

```rust
fn count(numbers: Vec<i32>, target: i32) -> usize {
    let mut found = 0;
    for n in numbers {
        if n == target {
            found += 1;
        }
    }
    found
}
```

## 26. Largest in a vector

```rust
fn largest(numbers: Vec<i32>) -> Option<i32> {
    if numbers.is_empty() {
        return None;
    }
    let mut best = numbers[0];
    for n in numbers {
        if n > best {
            best = n;
        }
    }
    Some(best)
}
```

## 27. Find the position

```rust
fn position(numbers: Vec<i32>, target: i32) -> Option<usize> {
    for i in 0..numbers.len() {
        if numbers[i] == target {
            return Some(i);
        }
    }
    None
}
```

## 28. Reverse a vector

```rust
fn reversed(numbers: Vec<i32>) -> Vec<i32> {
    let mut v = numbers;
    let mut result = Vec::new();
    while let Some(n) = v.pop() {
        result.push(n);
    }
    result
}
```

## 29. Undo

```rust
fn undo(actions: Vec<i32>) -> Vec<i32> {
    let mut stack = Vec::new();
    for action in actions {
        if action == 0 {
            stack.pop();
        } else {
            stack.push(action);
        }
    }
    stack
}
```

## 30. Row totals

```rust
fn row_totals(grid: Vec<Vec<i32>>) -> Vec<i32> {
    let mut totals = Vec::new();
    for row in grid {
        let mut total = 0;
        for n in row {
            total += n;
        }
        totals.push(total);
    }
    totals
}
```

## 31. Reverse text

```rust
fn reverse_text(text: &str) -> String {
    let mut result = String::new();
    for c in text.chars().rev() {
        result.push(c);
    }
    result
}
```

## 32. Longest word length

```rust
fn longest_word(sentence: &str) -> usize {
    let mut longest = 0;
    for word in sentence.split_whitespace() {
        if word.len() > longest {
            longest = word.len();
        }
    }
    longest
}
```

## 33. Count unique numbers

```rust
use std::collections::HashSet;

fn unique(numbers: Vec<i32>) -> usize {
    let mut seen = HashSet::new();
    for n in numbers {
        seen.insert(n);
    }
    seen.len()
}
```

## 34. First repeated number

```rust
use std::collections::HashSet;

fn first_repeat(numbers: Vec<i32>) -> Option<i32> {
    let mut seen = HashSet::new();
    for n in numbers {
        if !seen.insert(n) {
            return Some(n);
        }
    }
    None
}
```

## 35. Numbers in common

```rust
use std::collections::HashSet;

fn common(a: Vec<i32>, b: Vec<i32>) -> Vec<i32> {
    let a: HashSet<i32> = a.into_iter().collect();
    let b: HashSet<i32> = b.into_iter().collect();
    let mut result = Vec::new();
    for n in a {
        if b.contains(&n) {
            result.push(n);
        }
    }
    result.sort();
    result
}
```

## 36. Count each letter

```rust
use std::collections::HashMap;

fn letter_counts(text: &str) -> HashMap<char, u32> {
    let mut counts = HashMap::new();
    for c in text.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    counts
}
```

## 37. Most frequent number

```rust
use std::collections::HashMap;

fn most_frequent(numbers: Vec<i32>) -> Option<i32> {
    let mut counts = HashMap::new();
    for n in numbers {
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut best = None;
    let mut best_count = 0;
    for (number, count) in counts {
        if count > best_count || (count == best_count && Some(number) < best) {
            best = Some(number);
            best_count = count;
        }
    }
    best
}
```

## 38. Group words by length

```rust
use std::collections::BTreeMap;

fn group_by_length(sentence: &str) -> BTreeMap<usize, Vec<String>> {
    let mut groups = BTreeMap::new();
    for word in sentence.split_whitespace() {
        groups
            .entry(word.len())
            .or_insert(Vec::new())
            .push(word.to_string());
    }
    groups
}
```

## 39. Hot potato

```rust
use std::collections::VecDeque;

fn hot_potato(players: u32, passes: u32) -> u32 {
    let mut queue = VecDeque::new();
    for player in 1..=players {
        queue.push_back(player);
    }
    while queue.len() > 1 {
        for _ in 0..passes {
            if let Some(player) = queue.pop_front() {
                queue.push_back(player);
            }
        }
        queue.pop_front();
    }
    queue[0]
}
```

## 40. Two sum (part 2 finale)

```rust
use std::collections::HashMap;

fn two_sum(numbers: Vec<i32>, target: i32) -> Option<(usize, usize)> {
    let mut seen = HashMap::new();
    for i in 0..numbers.len() {
        let needed = target - numbers[i];
        if let Some(&j) = seen.get(&needed) {
            return Some((j, i));
        }
        seen.insert(numbers[i], i);
    }
    None
}
```
