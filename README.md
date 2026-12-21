# todo

A tiny todo-list manager for the command line, written in Rust as a learning project.
It uses only the standard library, no outside crates.

## Usage

```
cargo run -- add Buy milk     # add a task
cargo run -- list             # show all tasks
cargo run -- done 1           # mark task #1 as done
cargo run -- remove 1         # delete task #1
cargo run -- clear            # delete all finished tasks
cargo run -- help             # show help
```

Example:

```
$ cargo run -q -- list
  1. [x] Learn Rust
  2. [ ] Build a CLI tool

1 of 2 left
```

Tasks are saved in `todos.txt` in the folder you run it from.

## Building

Install Rust from <https://rustup.rs>, then:

```
cargo build --release
```

The program ends up at `target/release/todo` (`todo.exe` on Windows).
