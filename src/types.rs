pub struct LsFlags {
    pub l: bool,
    pub a: bool,
    pub f: bool,
    pub path: Vec<String>,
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

pub enum Command {
    Echo(Vec<String>),
    Cd(Vec<String>),
    Ls(LsFlags),
    Pwd,
    Cat(Vec<String>),
    Cp(String, String),
    Rm(RmFlag),
    Mv(String, String),
    Mkdir(Vec<String>),
    Exit,
    Unknown(String),
    Empty,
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