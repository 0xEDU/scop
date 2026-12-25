mod error;
mod model;
mod obj;
#[cfg(test)]
mod tests;

pub use error::ObjError;
pub use model::{FaceVertex, Model};
pub use obj::load;
