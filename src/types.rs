use std::fmt;

pub struct LsFlags {
    pub l: bool,
    pub a: bool,
    pub f: bool,
    pub path: Vec<String>,
}

impl LsFlags {
    pub fn new(l: bool, a: bool, f: bool, path: Vec<String>) -> Self {
        Self { l, a, f, path }
    }
}

pub struct RmFlag {
    pub r: bool,
    pub path: Vec<String>,
}

impl RmFlag {
    pub fn new(r: bool, path: Vec<String>) -> Self {
        Self { r, path }
    }
}

pub struct CpArgs {
    pub sources: Vec<String>,
    pub destination: String,
}

impl CpArgs {
    pub fn new(sources: Vec<String>, destination: String) -> Self {
        Self { sources, destination }
    }
}

pub struct MvArgs {
    pub sources: Vec<String>,
    pub destination: String,
}

impl MvArgs {
    pub fn new(sources: Vec<String>, destination: String) -> Self {
        Self { sources, destination }
    }
}

pub enum Command {
    Echo(Vec<String>),
    Cd(Vec<String>),
    Ls(LsFlags),
    Pwd,
    Cat(Vec<String>),
    Cp(CpArgs),
    Rm(RmFlag),
    Mv(MvArgs),
    Mkdir(Vec<String>),
    Exit(i32),
    Unknown(String),
    Empty,
    Clear,
}

#[derive(PartialEq)]
pub enum ParseState {
    Complete,
    IncomplateQuotes,
    IncomplateLineContinuation,
}

#[derive(Debug, PartialEq)]
pub enum CommandError {
    MultiArgs(String),
    MissingArgument(String),
    InvalidOption(String),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommandError::MultiArgs(msg) => write!(f, "{}", msg),
            CommandError::MissingArgument(msg) => write!(f, "{}", msg),
            CommandError::InvalidOption(msg) => write!(f, "{}", msg),
        }
    }
}

pub enum ReadResult {
    Input(String),
    CtrlC,
    CtrlD,
}

pub struct ShellState {
    pub current_path: String,
    pub old_path: String,
}

impl ShellState {
    pub fn new() -> Self {
        let current = std::env::current_dir()
            .unwrap_or_default()
            .display()
            .to_string();

        Self {
            current_path: current.clone(),
            old_path: current,
        }
    }
}