# Rust practice

Beginner Rust, learned by writing small programs: daily lessons, 80 practice questions, and notes from along the way.

| Folder or file | What is in it |
|---|---|
| [Daily/](Daily/) | One folder per day, with instructions, problems and solutions. Start with [day 1](Daily/day01/README.md). |
| [drills/](drills/README.md) | 80 questions with tests: data types, collections, ownership and borrowing |
| [notes.md](notes.md) | Questions and answers |
| [cheatsheet.md](cheatsheet.md) | Commands and syntax to look up quickly |

## Get a local copy

You need [Git](https://git-scm.com/downloads) and [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer. Check with `git --version` and `cargo --version`.

1. Clone the repository and go into it:

   ```sh
   git clone https://github.com/0x7067dot/rust.git
   cd rust
   ```

2. Run a program from day 1:

   ```sh
   cd Daily/day01
   cargo run --bin hello
   ```

   You should see `Hello, world!`.

3. Try the first drill:

   ```sh
   cd ../../drills
   cargo test --bin q01
   ```

   This **fails at first**, with `not yet implemented`. Open `src/bin/q01.rs`, replace `todo!()` with your answer, and run it again until you see `test result: ok`.

Run `cargo` inside a day's folder or inside `drills/`, not in the top folder: each one is a separate Rust project.

To keep your answers apart from the original questions, work on your own branch: `git switch -c my-answers`.

## Contributing

Corrections, clearer explanations and new questions are all welcome. For a typo or a small bug, go straight to a pull request. For something bigger, open an issue first so we can agree on it.

1. Fork the repository on GitHub, then clone your fork:

   ```sh
   git clone https://github.com/YOUR-USERNAME/rust.git
   cd rust
   ```

2. Create a branch from `main`:

   ```sh
   git switch -c fix-q12-hint
   ```

3. Make your change and check it (see below).
4. Commit and push it:

   ```sh
   git add path/to/changed-file
   git commit -m "Clarify the hint in question 12"
   git push -u origin fix-q12-hint
   ```

5. Open a pull request on GitHub. Say what you changed and why.

### Changing or adding a drill

- Each question lives in three places. Keep them in step: the question in `drills/src/bin/qNN.rs`, its answer in `drills/solutions/`, and its line in `drills/README.md`.
- Copy the layout of an existing question: the task, an example, a hint, and tests at the bottom.
- Check that the answer works: paste it into the question file, run `cargo test --bin qNN` from `drills/`, then put the unsolved version back.
- Questions marked **fix** are meant not to compile. Please don't repair them.
- Don't include your own answers to the drills in a pull request.

### Style

- Write for someone in their first weeks of Rust: short sentences, one new idea at a time.
- Format the Rust files you change with `rustfmt --edition 2024 path/to/file.rs`.
