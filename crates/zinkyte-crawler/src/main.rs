mod fetcher;
mod frontier;
mod renderer;
mod robots;

use fetcher::PoliteFetcher;
use frontier::Frontier;
use robots::RobotsCache;
use std::time::Duration;
use tracing::{info, warn};
use url::Url;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let fetcher = PoliteFetcher::new().expect("fetcher init");
    let robots = RobotsCache::new(fetcher.client());
    let frontier = Frontier::new();

    frontier.push("https://zeaipc.in/", 10, 0);
    info!("Zinkyte Crawler worker online");

    loop {
        if let Some(job) = frontier.pop_ready(Duration::from_millis(1200)) {
            if let Ok(parsed) = Url::parse(&job.url) {
                let (allowed, _delay) = robots
                    .is_allowed(parsed.scheme(), &job.domain, parsed.path())
                    .await;
                if !allowed {
                    continue;
                }
            }
            match fetcher.fetch(&job.url).await {
                Ok(page) if page.status == 200 => {
                    let html = if renderer::needs_js_rendering(&page.html) {
                        renderer::render_with_zikriyonium(&page.final_url, page.html).await
                    } else {
                        page.html
                    };
                    info!(url = %page.final_url, bytes = html.len(), "crawled page");
                }
                Ok(page) => warn!(url = %job.url, status = page.status, "non-200 response"),
                Err(e) => warn!(url = %job.url, error = %e, "fetch failed"),
            }
        } else {
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }
}
