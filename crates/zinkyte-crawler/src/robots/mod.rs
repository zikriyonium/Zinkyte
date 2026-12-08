use dashmap::DashMap;
use reqwest::Client;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct RobotsPolicy {
    pub disallowed_prefixes: Vec<String>,
    pub crawl_delay: Duration,
    pub fetched_at: Instant,
}

pub struct RobotsCache {
    cache: DashMap<String, RobotsPolicy>,
    http: Client,
}

impl RobotsCache {
    pub fn new(http: Client) -> Self {
        Self {
            cache: DashMap::new(),
            http,
        }
    }

    pub async fn is_allowed(&self, scheme: &str, domain: &str, path: &str) -> (bool, Duration) {
        if let Some(entry) = self.cache.get(domain) {
            if entry.fetched_at.elapsed() < Duration::from_secs(3600) {
                let blocked = entry
                    .disallowed_prefixes
                    .iter()
                    .any(|p| !p.is_empty() && path.starts_with(p));
                return (!blocked, entry.crawl_delay);
            }
        }

        let robots_url = format!("{scheme}://{domain}/robots.txt");
        let policy = match self.http.get(&robots_url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let text = resp.text().await.unwrap_or_default();
                parse_robots(&text)
            }
            _ => RobotsPolicy {
                disallowed_prefixes: Vec::new(),
                crawl_delay: Duration::from_millis(1000),
                fetched_at: Instant::now(),
            },
        };

        let blocked = policy
            .disallowed_prefixes
            .iter()
            .any(|p| !p.is_empty() && path.starts_with(p));
        let delay = policy.crawl_delay;
        self.cache.insert(domain.to_string(), policy);
        (!blocked, delay)
    }
}

fn parse_robots(body: &str) -> RobotsPolicy {
    let mut in_applicable_group = false;
    let mut disallowed = Vec::new();
    let mut crawl_delay = Duration::from_millis(1000);

    for raw_line in body.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            match key.as_str() {
                "user-agent" => {
                    let ua = val.to_ascii_lowercase();
                    in_applicable_group = ua == "*" || ua.contains("zinkytebot");
                }
                "disallow" if in_applicable_group => {
                    disallowed.push(val.to_string());
                }
                "crawl-delay" if in_applicable_group => {
                    if let Ok(secs) = val.parse::<u64>() {
                        crawl_delay = Duration::from_secs(secs.clamp(1, 30));
                    }
                }
                _ => {}
            }
        }
    }

    RobotsPolicy {
        disallowed_prefixes: disallowed,
        crawl_delay,
        fetched_at: Instant::now(),
    }
}
