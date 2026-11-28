use std::error::Error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct CommunicationError;

impl fmt::Display for CommunicationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Error while communicating with radio")
    }
}

impl Error for CommunicationError {}
