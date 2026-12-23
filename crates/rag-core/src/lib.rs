pub mod error;
pub mod models;
use error::{RagError, Result};

pub fn ping_rag() -> String {
    "pong".to_string()
}