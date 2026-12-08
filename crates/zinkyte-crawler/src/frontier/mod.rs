use dashmap::DashMap;
use std::collections::BinaryHeap;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use url::Url;
use zinkyte_common::url_norm::{normalize_url, url_hash_hex};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CrawlJob {
    pub priority: u8,
    pub url: String,
    pub domain: String,
    pub depth: u8,
}

impl Ord for CrawlJob {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.depth.cmp(&self.depth))
    }
}

impl PartialOrd for CrawlJob {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

pub struct Frontier {
    queue: Mutex<BinaryHeap<CrawlJob>>,
    seen: DashMap<String, ()>,
    domain_next_allowed: DashMap<String, Instant>,
}

impl Default for Frontier {
    fn default() -> Self {
        Self::new()
    }
}

impl Frontier {
    pub fn new() -> Self {
        Self {
            queue: Mutex::new(BinaryHeap::new()),
            seen: DashMap::new(),
            domain_next_allowed: DashMap::new(),
        }
    }

    pub fn push(&self, raw_url: &str, priority: u8, depth: u8) -> bool {
        let Ok(norm) = normalize_url(raw_url) else {
            return false;
        };
        let hash = url_hash_hex(&norm);
        if self.seen.insert(hash, ()).is_some() {
            return false;
        }
        let Ok(parsed) = Url::parse(&norm) else {
            return false;
        };
        let Some(domain) = parsed.host_str().map(str::to_string) else {
            return false;
        };

        if let Ok(mut q) = self.queue.lock() {
            q.push(CrawlJob {
                priority,
                url: norm,
                domain,
                depth,
            });
            true
        } else {
            false
        }
    }

    pub fn pop_ready(&self, default_delay: Duration) -> Option<CrawlJob> {
        let mut q = self.queue.lock().ok()?;
        let job = q.pop()?;
        let now = Instant::now();

        if let Some(next_ok) = self.domain_next_allowed.get(&job.domain) {
            if now < *next_ok {
                q.push(job);
                return None;
            }
        }
        self.domain_next_allowed
            .insert(job.domain.clone(), now + default_delay);
        Some(job)
    }
}
