# Solutions, part 1: Data types and control flow

Try the question first. There is usually more than one good answer.

## 1. Add two numbers

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

## 2. Area of a rectangle

```rust
fn area(width: u32, height: u32) -> u32 {
    let area = width * height;
    area
}
```

## 3. Celsius to Fahrenheit

```rust
fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}
```

## 4. Average of two integers

```rust
fn average(a: i32, b: i32) -> f64 {
    (a + b) as f64 / 2.0
}
```

## 5. Minutes to hours and minutes

```rust
fn split_minutes(total: u32) -> (u32, u32) {
    (total / 60, total % 60)
}
```

## 6. Positive, negative or zero

```rust
fn sign(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}
```

## 7. Largest of three

```rust
fn largest(a: i32, b: i32, c: i32) -> i32 {
    let mut best = a;
    if b > best {
        best = b;
    }
    if c > best {
        best = c;
    }
    best
}
```

## 8. Leap year

```rust
fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}
```

## 9. Score to grade

```rust
fn grade(score: u32) -> char {
    match score {
        0..=49 => 'F',
        50..=74 => 'C',
        75..=89 => 'B',
        _ => 'A',
    }
}
```

## 10. Days in a month

```rust
fn days_in_month(month: u32) -> u32 {
    match month {
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => 0,
    }
}
```

## 11. Is it a vowel?

```rust
fn is_vowel(c: char) -> bool {
    match c.to_ascii_lowercase() {
        'a' | 'e' | 'i' | 'o' | 'u' => true,
        _ => false,
    }
}
```

## 12. Sum from 1 to n

```rust
fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}
```

## 13. Factorial

```rust
fn factorial(n: u64) -> u64 {
    let mut result = 1;
    for i in 1..=n {
        result *= i;
    }
    result
}
```

## 14. Count the digits

```rust
fn count_digits(n: u32) -> u32 {
    let mut rest = n;
    let mut count = 1;
    while rest >= 10 {
        rest /= 10;
        count += 1;
    }
    count
}
```

## 15. Reverse a number

```rust
fn reverse(n: u32) -> u32 {
    let mut rest = n;
    let mut result = 0;
    while rest > 0 {
        result = result * 10 + rest % 10;
        rest /= 10;
    }
    result
}
```

## 16. First power of two above a limit

```rust
fn power_above(limit: u32) -> u32 {
    let mut power = 1;
    loop {
        if power > limit {
            break power;
        }
        power *= 2;
    }
}
```

## 17. Prime number

```rust
fn is_prime(n: u32) -> bool {
    if n < 2 {
        return false;
    }
    for divisor in 2..n {
        if n % divisor == 0 {
            return false;
        }
    }
    true
}
```

## 18. Two dice

```rust
fn dice_ways(sides: u32, target: u32) -> u32 {
    let mut ways = 0;
    for first in 1..=sides {
        for second in 1..=sides {
            if first + second == target {
                ways += 1;
            }
        }
    }
    ways
}
```

## 19. Add without overflowing

```rust
fn capped_add(a: u8, b: u8) -> u8 {
    let sum = a as u16 + b as u16;
    if sum > 255 {
        255
    } else {
        sum as u8
    }
}
```

## 20. Calculator (part 1 finale)

```rust
fn calculate(a: i32, op: char, b: i32) -> Option<i32> {
    match op {
        '+' => Some(a + b),
        '-' => Some(a - b),
        '*' => Some(a * b),
        '/' => {
            if b == 0 {
                None
            } else {
                Some(a / b)
            }
        }
        _ => None,
    }
}
```
