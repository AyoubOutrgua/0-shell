# 0-shell

A minimalist shell, written in Rust, that reimplements core terminal commands from scratch — without relying on `bash`, `sh`, or any external binaries. It mimics the everyday behavior and feel of `bash` (prompt, command loop, familiar built-ins), while every command is implemented internally in Rust rather than delegated to the system.

## Team

- **aoutrgua**
- **melghama**

## Project Goal

Understand and work with the low-level mechanics of a Unix shell: the read/execute loop, current-directory tracking, file system operations, and error handling — all built using Rust's safe abstractions (`std::fs`, `std::env`, `std::io`, etc.) instead of raw system calls or external executables.

## How It Works

On startup, `0-shell` displays a `$ ` prompt and waits for a command. Each input line is parsed and executed internally (no `fork`/`execve` into a system binary). The shell returns to the prompt once the command finishes, and exits cleanly on `Ctrl+D` (EOF) or the `exit` command.

```
$ pwd
/home/user/0-shell
$ ls -l
total 0
drwxr-xr-x  2 user  user   4096 Feb  5 09:21 src
-rw-r--r--  1 user  user    512 Feb  5 09:21 Cargo.toml
$ echo "Hello There"
Hello There
$ something
Command 'something' not found
$ exit
```

## Implemented Commands

| Command | Description |
|---|---|
| `echo` | Prints its arguments, including ones wrapped in double quotes |
| `cd` | Changes the current directory; with no argument, goes to `$HOME` |
| `ls` | Lists directory contents; supports `-l`, `-a`, `-F` |
| `pwd` | Prints the current working directory |
| `cat` | Prints the contents of one or more files |
| `cp` | Copies files and directories |
| `rm` | Removes files; supports `-r` for directories |
| `mv` | Moves/renames files and directories |
| `mkdir` | Creates one or more directories |
| `exit` | Exits the shell |
| `clear` | (bonus) Clears the terminal screen |

Any unrecognized command prints:
```
Command '<name>' not found
```

## Constraints Respected

- No calls to external binaries or system shells (`bash -c`, etc.)
- No pipes (`|`), no redirections (`>`, `<`), no globbing (`*`) — basic command syntax only
- Errors are handled without crashing the shell (missing files, permission issues, invalid arguments, etc.)

## Project Structure

```
├── src
│   ├── commands
│   │   ├── cat.rs
│   │   ├── cd.rs
│   │   ├── clear.rs
│   │   ├── cp.rs
│   │   ├── echo.rs
│   │   ├── exit.rs
│   │   ├── ls.rs
│   │   ├── mkdir.rs
│   │   ├── mod.rs
│   │   ├── mv.rs
│   │   ├── pwd.rs
│   │   └── rm.rs
│   ├── helpers
│   │   └── mod.rs
│   ├── input
│   │   └── mod.rs
│   ├── parser
│   │   ├── mod.rs
│   │   └── parse_commands.rs
│   ├── ui
│   │   └── mod.rs
│   ├── main.rs
│   └── types.rs
├── .gitignore
├── Cargo.lock
├── Cargo.toml
├── README.md
```


## Clone

```bash
git clone https://learn.zone01oujda.ma/git/melghama/0-shell.git
cd 0-shell
```

## Run

```bash
cargo run
```

## Error Handling

The shell should never crash, regardless of input:
- unknown command → clear error message, back to the prompt
- missing file/directory, insufficient permissions, missing or invalid arguments → explicit error message per command, without breaking the session


## Bonus Features

- Handle `Ctrl+C` without crashing
- Prompt showing current directory (e.g. `~/projects/0-shell $`)
- Environment variables (`$HOME`)
- `clear` command