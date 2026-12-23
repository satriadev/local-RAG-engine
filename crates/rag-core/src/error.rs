use thiserror::Error;

#[derive(Error, Debug)]
pub enum RagError {
    #[error("Gagal membaca atau menulis file (I/O): {0}")]
    Io(#[from] std::io::Error),

    #[error("Gagal mem-parsing data: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("Kesalahan database: {0}")]
    Database(String),

    #[error("Gagal membuat embedding: {0}")]
    Embedding(String),
}

pub type Result<T> = std::result::Result<T, RagError>;