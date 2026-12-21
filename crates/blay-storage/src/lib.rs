//! Local SQLite persistence for blay.me.
//!
//! Phase 1 provides the connection bootstrap, embedded SQL migrations, the
//! built-in theme seed, and the settings/theme repositories. A single writer
//! thread and the remaining repositories are introduced with their engines in
//! later phases; the schema already reserves their tables.

#![forbid(unsafe_code)]

pub mod db;
pub mod error;
pub mod migrator;
pub mod repo;
pub mod seed;
pub mod writer;

pub use db::{Database, StorageHealth};
pub use error::StorageError;
pub use writer::{DbClient, DbWriter};
