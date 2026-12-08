pub mod error;
pub mod models;
pub mod url_norm;

pub use error::{Result, ZinkyteError};
pub use models::{CrawledDocument, SearchHit, SearchQuery};
