use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use zinkyte_common::{Result, ZinkyteError};

const ZDB_MAX_BATCH: usize = 100; // Matches ZikriyonDB MAX_BATCH limit

#[derive(Debug, Clone)]
pub struct ZikriyonClient {
    base_url: String,
    api_key: String,
    http: Client,
}

#[derive(Debug, Serialize)]
pub struct SqlStatement {
    pub sql: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<Value>,
}

#[derive(Debug, Deserialize)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<Value>>,
    pub rows_affected: u64,
    pub last_insert_id: Option<i64>,
}

impl ZikriyonClient {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>) -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(10))
            .pool_max_idle_per_host(16)
            .build()
            .map_err(|e| ZinkyteError::Database(e.to_string()))?;

        Ok(Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            api_key: api_key.into(),
            http,
        })
    }

    pub async fn health(&self) -> Result<()> {
        let resp = self
            .http
            .get(format!("{}/v1/health", self.base_url))
            .send()
            .await
            .map_err(|e| ZinkyteError::Database(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(ZinkyteError::Database(format!("health check {}", resp.status())));
        }
        Ok(())
    }

    pub async fn query(&self, sql: &str, params: Vec<Value>) -> Result<QueryResult> {
        let body = SqlStatement {
            sql: sql.to_string(),
            params,
        };
        let resp = self
            .http
            .post(format!("{}/v1/query", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| ZinkyteError::Database(e.to_string()))?;

        if !resp.status().is_success() {
            let text = resp.text().await.unwrap_or_default();
            return Err(ZinkyteError::Database(text));
        }

        resp.json::<QueryResult>()
            .await
            .map_err(|e| ZinkyteError::Database(e.to_string()))
    }

    pub async fn batch_chunked(&self, stmts: Vec<SqlStatement>) -> Result<()> {
        for chunk in stmts.chunks(ZDB_MAX_BATCH) {
            let payload = serde_json::json!({ "statements": chunk });
            let resp = self
                .http
                .post(format!("{}/v1/batch", self.base_url))
                .bearer_auth(&self.api_key)
                .json(&payload)
                .send()
                .await
                .map_err(|e| ZinkyteError::Database(e.to_string()))?;

            if !resp.status().is_success() {
                let text = resp.text().await.unwrap_or_default();
                return Err(ZinkyteError::Database(text));
            }
        }
        Ok(())
    }
}
