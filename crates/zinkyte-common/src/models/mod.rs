use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrawledDocument {
    pub doc_id: Uuid,
    pub url: String,
    pub domain: String,
    pub title: String,
    pub clean_markdown: String,
    pub plain_text: String,
    pub language: String,
    pub simhash: u64,
    pub slop_score: f32,
    pub crawled_at_unix: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchQuery {
    pub query: String,
    pub tenant_id: Option<String>,
    pub language_hint: Option<String>,
    pub lens: Option<String>,
    pub limit: usize,
    pub offset: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub doc_id: Uuid,
    pub url: String,
    pub title: String,
    pub snippet: String,
    pub score: f32,
    pub has_clean_view: bool,
}
