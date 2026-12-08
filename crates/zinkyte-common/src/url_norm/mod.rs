use crate::{Result, ZinkyteError};
use sha2::{Digest, Sha256};
use url::Url;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "fbclid",
    "gclid",
    "ref",
];

pub fn normalize_url(raw: &str) -> Result<String> {
    let mut parsed = Url::parse(raw.trim()).map_err(|e| ZinkyteError::InvalidUrl(e.to_string()))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(ZinkyteError::InvalidUrl("only http/https supported".into()));
    }
    parsed.set_fragment(None);

    let pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .filter(|(k, _)| !TRACKING_PARAMS.contains(&k.as_ref()))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    if pairs.is_empty() {
        parsed.set_query(None);
    } else {
        let mut qp = parsed.query_pairs_mut();
        qp.clear();
        for (k, v) in pairs {
            qp.append_pair(&k, &v);
        }
    }

    Ok(parsed.to_string())
}

pub fn url_hash_hex(normalized_url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(normalized_url.as_bytes());
    format!("{:x}", hasher.finalize().iter().fold(0u128, |acc, &b| (acc << 8) | b as u128))
}
