use std::{error::Error, fmt, io};

#[derive(Debug)]
pub enum ObjError {
    Io(io::Error),
    Record { line: usize, reason: String },
    NoFaces,
}

impl fmt::Display for ObjError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Record { line, reason } => write!(f, "{line}: {reason}"),
            Self::NoFaces => write!(f, "no faces found"),
        }
    }
}

impl Error for ObjError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
