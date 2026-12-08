use reqwest::Client;
use std::time::Duration;
use zinkyte_common::{Result, ZinkyteError};

const MAX_HTML_BYTES: usize = 5 * 1024 * 1024; // 5 MB cap per page

pub struct FetchedPage {
    pub final_url: String,
    pub status: u16,
    pub html: String,
}

#[derive(Clone)]
pub struct PoliteFetcher {
    http: Client,
}

impl PoliteFetcher {
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .user_agent("ZinkyteBot/1.0 (+https://zinkyte.com/bot)")
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .map_err(|e| ZinkyteError::Network(e.to_string()))?;
        Ok(Self { http })
    }

    pub fn client(&self) -> Client {
        self.http.clone()
    }

    pub async fn fetch(&self, url: &str) -> Result<FetchedPage> {
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| ZinkyteError::Network(e.to_string()))?;

        let status = resp.status().as_u16();
        let final_url = resp.url().to_string();
        let bytes = resp
            .bytes()
            .await
            .map_err(|e| ZinkyteError::Network(e.to_string()))?;

        if bytes.len() > MAX_HTML_BYTES {
            return Err(ZinkyteError::Network("page exceeds 5MB limit".into()));
        }

        Ok(FetchedPage {
            final_url,
            status,
            html: String::from_utf8_lossy(&bytes).into_owned(),
        })
    }
}
