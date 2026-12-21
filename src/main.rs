//! A tiny todo-list manager for the command line.
//!
//! Usage:
//!   todo add Buy milk      add a task
//!   todo list              show all tasks
//!   todo done 2            mark task #2 as done
//!   todo remove 2          delete task #2
//!   todo clear             delete all finished tasks
//!
//! Tasks are saved in `todos.txt` in the current folder, one per line,
//! written as `0|text` (not done) or `1|text` (done).

use std::env;
use std::fs;
use std::process;

const FILE: &str = "todos.txt";

// A `struct` groups related data, like a class without inheritance.
struct Task {
    text: String, // `String` owns its text on the heap
    done: bool,
}

fn main() {
    // Collect the command-line arguments into a Vec (a growable list).
    // args[0] is the program name, so the real input starts at args[1].
    let args: Vec<String> = env::args().collect();

    // `match` is like a switch statement, but the compiler makes sure
    // every case is handled. `.map(|s| s.as_str())` turns Option<&String>
    // into Option<&str> so we can compare it with plain string literals.
    let command = args.get(1).map(|s| s.as_str());

    // Commands return Result<(), String>: Ok(()) on success,
    // Err(message) when something goes wrong. Rust has no exceptions.
    let result = match command {
        Some("add") => add(&args[2..]),
        Some("list") | None => list(),
        Some("done") => done(args.get(2)),
        Some("remove") => remove(args.get(2)),
        Some("clear") => clear(),
        Some("help") => {
            print_help();
            Ok(())
        }
        Some(other) => Err(format!("unknown command '{other}'. Try 'todo help'.")),
    };

    if let Err(message) = result {
        eprintln!("Error: {message}");
        process::exit(1);
    }
}

fn print_help() {
    println!("todo - a tiny todo list");
    println!();
    println!("  todo add <text>     add a task");
    println!("  todo list           show all tasks");
    println!("  todo done <number>  mark a task as done");
    println!("  todo remove <num>   delete a task");
    println!("  todo clear          delete all finished tasks");
}

// ---------- Commands ----------

// `&[String]` is a *slice*: a borrowed view into part of the Vec.
// We only read the words, so borrowing is enough; no copy is made.
fn add(words: &[String]) -> Result<(), String> {
    if words.is_empty() {
        return Err("what should I add? e.g. todo add Buy milk".to_string());
    }
    let text = words.join(" ");

    // `mut` is required to change a variable. Variables are
    // immutable by default in Rust.
    let mut tasks = load()?; // `?` returns early if load() failed
    tasks.push(Task { text: text.clone(), done: false });
    save(&tasks)?;

    println!("Added #{}: {text}", tasks.len());
    Ok(())
}

fn list() -> Result<(), String> {
    let tasks = load()?;
    if tasks.is_empty() {
        println!("Nothing to do! Add a task with: todo add <text>");
        return Ok(());
    }
    // `.iter().enumerate()` gives (index, item) pairs.
    for (i, task) in tasks.iter().enumerate() {
        let mark = if task.done { "x" } else { " " };
        println!("{:>3}. [{mark}] {}", i + 1, task.text);
    }
    let left = tasks.iter().filter(|t| !t.done).count();
    println!("\n{left} of {} left", tasks.len());
    Ok(())
}

fn done(arg: Option<&String>) -> Result<(), String> {
    let mut tasks = load()?;
    let index = parse_number(arg, tasks.len())?;

    // `&mut` is a mutable borrow: we change the task in place.
    let task = &mut tasks[index];
    task.done = true;
    println!("Done: {}", task.text);

    save(&tasks)
}

fn remove(arg: Option<&String>) -> Result<(), String> {
    let mut tasks = load()?;
    let index = parse_number(arg, tasks.len())?;

    // `remove` moves the Task out of the Vec and gives us ownership of it.
    let task = tasks.remove(index);
    println!("Removed: {}", task.text);

    save(&tasks)
}

fn clear() -> Result<(), String> {
    let mut tasks = load()?;
    let before = tasks.len();
    tasks.retain(|t| !t.done); // keep only unfinished tasks
    println!("Cleared {} finished task(s)", before - tasks.len());
    save(&tasks)
}

// ---------- Helpers ----------

/// Turn the user's "2" into a valid 0-based index, or explain what's wrong.
fn parse_number(arg: Option<&String>, count: usize) -> Result<usize, String> {
    let raw = arg.ok_or("which task? Give its number, e.g. todo done 2")?;
    let n: usize = raw
        .parse()
        .map_err(|_| format!("'{raw}' is not a number"))?;
    if n == 0 || n > count {
        return Err(format!("there is no task #{n} (you have {count})"));
    }
    Ok(n - 1)
}

/// Read tasks from the file. A missing file just means an empty list.
fn load() -> Result<Vec<Task>, String> {
    let contents = match fs::read_to_string(FILE) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("could not read {FILE}: {e}")),
    };

    let mut tasks = Vec::new();
    for line in contents.lines() {
        // `split_once` returns Option<(&str, &str)>: None if there's no '|'.
        if let Some((flag, text)) = line.split_once('|') {
            tasks.push(Task {
                done: flag == "1",
                text: text.to_string(),
            });
        }
    }
    Ok(tasks)
}

/// Write all tasks back to the file.
fn save(tasks: &[Task]) -> Result<(), String> {
    let mut out = String::new();
    for task in tasks {
        let flag = if task.done { "1" } else { "0" };
        out.push_str(&format!("{flag}|{}\n", task.text));
    }
    fs::write(FILE, out).map_err(|e| format!("could not write {FILE}: {e}"))
}
