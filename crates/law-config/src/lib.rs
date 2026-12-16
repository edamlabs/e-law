//! Configuration: loading, layering and selection.

mod cargo;
mod catalogue;
mod config;
mod exceptions;
mod fault;
mod load;
mod schema;
mod select;
mod set;

pub use catalogue::{Manifest, TRACKED};
pub use config::{Config, Seal, Source};
pub use exceptions::Exceptions;
pub use fault::{Fault, Lacking, Misdeclared};
pub use law_model::Overrides;
pub use load::{Loaded, Project, catalogue, discover, load};
pub use schema::{Schemas, schema};
pub use select::Selection;
