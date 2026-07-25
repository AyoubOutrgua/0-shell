# 0-Shell Architecture & Directory Structure

``` 
zero-shell/
├── Cargo.toml           # Project metadata and dependencies
└── src/
    ├── main.rs          # Main entry point: Contains the REPL (Read-Eval-Print Loop) engine
    ├── types.rs         # Shared Data Structures: Enums for Commands and Flags (The Contract)
    │
    ├── parser/          
    │   └── mod.rs       # Main parser logic: Splits raw user input and converts it into Command Enums
    │
    ├── ui/              
    │   ├── mod.rs       # UI module exporter
    │   ├── banner.rs    # Displays the initial ASCII art welcome message (0-SHELL)
    │   └── prompt.rs    # Handles the dynamic, colorized shell prompt (e.g., current path)
    │
    └── commands/        
        ├── mod.rs       # Commands module exporter: Aggregates all command modules
        ├── ls.rs        # 'ls' command execution (Handles -l, -a, -F flags and metadata)
        ├── cd.rs        # 'cd' command execution (Changes current working directory)
        ├── echo.rs      # 'echo' command execution (Prints arguments to standard output)
        ├── pwd.rs       # 'pwd' command execution (Prints current working directory)
        ├── cat.rs       # 'cat' command execution (Reads and prints file contents)
        ├── cp.rs        # 'cp' command execution (Copies files/directories)
        ├── rm.rs        # 'rm' command execution (Removes files/directories, handles -r flag)
        ├── mv.rs        # 'mv' command execution (Moves or renames files/directories)
        ├── mkdir.rs     # 'mkdir' command execution (Creates new directories)
        └── exit.rs      # 'exit' command execution (Terminates the shell gracefully)
```