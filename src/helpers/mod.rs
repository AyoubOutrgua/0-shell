use std::io::Error;
use std::io::ErrorKind;

pub fn format_error(err: &Error) -> String {
    match err.kind() {
        ErrorKind::NotFound => "No such file or directory".to_string(),
        ErrorKind::PermissionDenied => "Permission denied".to_string(),
        ErrorKind::AlreadyExists => "File exists".to_string(),
        ErrorKind::IsADirectory => "Is a directory".to_string(),
        ErrorKind::NotADirectory => "Not a directory".to_string(),
        ErrorKind::DirectoryNotEmpty => "Directory not empty".to_string(),
        ErrorKind::InvalidInput => "Invalid argument".to_string(),
        _ => err.to_string(),
    }
}
