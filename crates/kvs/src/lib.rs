use thiserror::Error;

#[derive(Error, Debug)]
#[non_exhaustive]
pub enum KvsError {
    #[error("key not found")]
    NotFound,
}

pub type Result<T> = std::result::Result<T, KvsError>;

pub mod arena;
pub mod bst;
pub mod parent_tree;

mod engine;
pub use engine::Engine;

#[cfg(test)]
mod tests {}
