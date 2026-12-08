use scraper::{Html, Selector};
use serde_json::Value;

pub fn extract_json_ld(raw_html: &str) -> Vec<Value> {
    let doc = Html::parse_document(raw_html);
    let sel = Selector::parse(r#"script[type="application/ld+json"]"#).unwrap();
    doc.select(&sel)
        .filter_map(|el| {
            let raw = el.text().collect::<String>();
            serde_json::from_str::<Value>(raw.trim()).ok()
        })
        .collect()
}
