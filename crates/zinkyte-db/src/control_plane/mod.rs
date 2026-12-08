use crate::client::ZikriyonClient;
use serde_json::json;
use zinkyte_common::Result;

pub struct ControlPlane {
    db: ZikriyonClient,
}

impl ControlPlane {
    pub fn new(db: ZikriyonClient) -> Self {
        Self { db }
    }

    pub async fn is_domain_blocked(&self, domain: &str) -> Result<bool> {
        let res = self
            .db
            .query(
                "SELECT status FROM zinkyte_domains WHERE domain = ?",
                vec![json!(domain)],
            )
            .await?;

        Ok(res
            .rows
            .first()
            .and_then(|r| r.first())
            .and_then(|v| v.as_str())
            == Some("blocked"))
    }

    pub async fn block_domain(&self, domain: &str) -> Result<()> {
        self.db
            .query(
                "INSERT INTO zinkyte_domains (domain, status, crawl_delay_ms, trust_score)
                 VALUES (?, 'blocked', 0, 0.0)",
                vec![json!(domain)],
            )
            .await?;
        Ok(())
    }
}
