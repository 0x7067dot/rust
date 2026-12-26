# Rust drills

80 small questions in four parts. They start very easy and get a little harder each time.

| Part | Questions | You will practise |
|---|---|---|
| 1 | 1 to 20 | data types, `if`, `match` and loops |
| 2 | 21 to 40 | arrays, `Vec`, `String`, `HashSet`, `HashMap`, `BTreeMap`, `VecDeque` |
| 3 | 41 to 60 | ownership: moves, copies, clones and drops |
| 4 | 61 to 80 | borrowing: `&`, `&mut`, slices and a first look at lifetimes |

## How to work

1. Go into this folder: `cd drills` (from `practice/`).
2. Open a question, for example [src/bin/q01.rs](src/bin/q01.rs). The task is at the top.
3. Replace `todo!()` with your code.
4. Check it:

   ```sh
   cargo test --bin q01
   ```

   `test result: ok` means it is solved. Otherwise read the message: `left` is what your code gave and `right` is what was expected.
5. Tick the question off below.

Always include `--bin qNN`. Questions marked **fix** don't compile until you repair them, so a plain `cargo test` fails. Your editor will show errors in those files too. For those, `rustc --explain E0382` (with the code from your error) explains the problem.

**If you are stuck:** spend about 15 minutes on it, then look at the solution, close it, and write the answer yourself from memory. Redo that question the next day.

## Part 1: Data types and control flow

Solutions: [part1.md](solutions/part1.md)

- [ ] [1. Add two numbers](src/bin/q01.rs)
- [ ] [2. Area of a rectangle](src/bin/q02.rs)
- [ ] [3. Celsius to Fahrenheit](src/bin/q03.rs)
- [ ] [4. Average of two integers](src/bin/q04.rs)
- [ ] [5. Minutes to hours and minutes](src/bin/q05.rs)
- [ ] [6. Positive, negative or zero](src/bin/q06.rs)
- [ ] [7. Largest of three](src/bin/q07.rs)
- [ ] [8. Leap year](src/bin/q08.rs)
- [ ] [9. Score to grade](src/bin/q09.rs)
- [ ] [10. Days in a month](src/bin/q10.rs)
- [ ] [11. Is it a vowel?](src/bin/q11.rs)
- [ ] [12. Sum from 1 to n](src/bin/q12.rs)
- [ ] [13. Factorial](src/bin/q13.rs)
- [ ] [14. Count the digits](src/bin/q14.rs)
- [ ] [15. Reverse a number](src/bin/q15.rs)
- [ ] [16. First power of two above a limit](src/bin/q16.rs)
- [ ] [17. Prime number](src/bin/q17.rs)
- [ ] [18. Two dice](src/bin/q18.rs)
- [ ] [19. Add without overflowing](src/bin/q19.rs)
- [ ] [20. Calculator (part 1 finale)](src/bin/q20.rs)

## Part 2: Collections

Solutions: [part2.md](solutions/part2.md)

- [ ] [21. Sum an array](src/bin/q21.rs)
- [ ] [22. Build a vector](src/bin/q22.rs)
- [ ] [23. First and last](src/bin/q23.rs)
- [ ] [24. Keep the even numbers](src/bin/q24.rs)
- [ ] [25. Count a number](src/bin/q25.rs)
- [ ] [26. Largest in a vector](src/bin/q26.rs)
- [ ] [27. Find the position](src/bin/q27.rs)
- [ ] [28. Reverse a vector](src/bin/q28.rs)
- [ ] [29. Undo](src/bin/q29.rs)
- [ ] [30. Row totals](src/bin/q30.rs)
- [ ] [31. Reverse text](src/bin/q31.rs)
- [ ] [32. Longest word length](src/bin/q32.rs)
- [ ] [33. Count unique numbers](src/bin/q33.rs)
- [ ] [34. First repeated number](src/bin/q34.rs)
- [ ] [35. Numbers in common](src/bin/q35.rs)
- [ ] [36. Count each letter](src/bin/q36.rs)
- [ ] [37. Most frequent number](src/bin/q37.rs)
- [ ] [38. Group words by length](src/bin/q38.rs)
- [ ] [39. Hot potato](src/bin/q39.rs)
- [ ] [40. Two sum (part 2 finale)](src/bin/q40.rs)

## Part 3: Ownership

Solutions: [part3.md](solutions/part3.md)

- [ ] [41. Two copies](src/bin/q41.rs) (**fix**)
- [ ] [42. Quiz: copy or move?](src/bin/q42.rs)
- [ ] [43. Take it and give it back](src/bin/q43.rs)
- [ ] [44. Move into a vector](src/bin/q44.rs)
- [ ] [45. Return the text and its length](src/bin/q45.rs)
- [ ] [46. Moved into a function](src/bin/q46.rs) (**fix**)
- [ ] [47. Moved in a loop](src/bin/q47.rs) (**fix**)
- [ ] [48. The loop ate my vector](src/bin/q48.rs) (**fix**)
- [ ] [49. Moved in only one branch](src/bin/q49.rs) (**fix**)
- [ ] [50. Quiz: who is dropped first?](src/bin/q50.rs)
- [ ] [51. Happy birthday](src/bin/q51.rs)
- [ ] [52. Take a struct apart](src/bin/q52.rs) (**fix**)
- [ ] [53. Take one item out of a vector](src/bin/q53.rs) (**fix**)
- [ ] [54. Excite everyone](src/bin/q54.rs)
- [ ] [55. Sort into two piles](src/bin/q55.rs)
- [ ] [56. Unwrap an owned Option](src/bin/q56.rs)
- [ ] [57. Leave the seat](src/bin/q57.rs)
- [ ] [58. Pizza builder](src/bin/q58.rs)
- [ ] [59. Merge two stock lists](src/bin/q59.rs)
- [ ] [60. Group the orders (part 3 finale)](src/bin/q60.rs)

## Part 4: Ownership and borrowing

Solutions: [part4.md](solutions/part4.md)

- [ ] [61. Lend it instead](src/bin/q61.rs) (**fix**)
- [ ] [62. Sum without taking](src/bin/q62.rs)
- [ ] [63. Count the long words](src/bin/q63.rs)
- [ ] [64. Change it in place](src/bin/q64.rs)
- [ ] [65. Double every number](src/bin/q65.rs)
- [ ] [66. The missing mut](src/bin/q66.rs) (**fix**)
- [ ] [67. Swap two numbers](src/bin/q67.rs)
- [ ] [68. Two writers at once](src/bin/q68.rs) (**fix**)
- [ ] [69. Reading while writing](src/bin/q69.rs) (**fix**)
- [ ] [70. Quiz: the borrowing rules](src/bin/q70.rs)
- [ ] [71. First word](src/bin/q71.rs)
- [ ] [72. A reference to nothing](src/bin/q72.rs) (**fix**)
- [ ] [73. Trim the ends](src/bin/q73.rs)
- [ ] [74. Borrow the largest](src/bin/q74.rs)
- [ ] [75. Bank account](src/bin/q75.rs)
- [ ] [76. The longer text](src/bin/q76.rs) (**fix**)
- [ ] [77. Changing a vector while looping over it](src/bin/q77.rs) (**fix**)
- [ ] [78. Count words by borrowing](src/bin/q78.rs)
- [ ] [79. Find a player to change](src/bin/q79.rs)
- [ ] [80. Library (part 4 finale)](src/bin/q80.rs)
