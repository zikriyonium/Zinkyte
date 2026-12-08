use scraper::{Html, Selector};

pub struct ExtractedContent {
    pub title: String,
    pub plain_text: String,
    pub clean_markdown: String,
    pub link_count: usize,
}

pub fn extract_clean_content(raw_html: &str) -> ExtractedContent {
    let doc = Html::parse_document(raw_html);
    let title_sel = Selector::parse("title").unwrap();
    let h1_sel = Selector::parse("h1, h2, h3").unwrap();
    let p_sel = Selector::parse("p, li, pre, code").unwrap();
    let a_sel = Selector::parse("a").unwrap();

    let title = doc
        .select(&title_sel)
        .next()
        .map(|el| el.text().collect::<String>().trim().to_string())
        .unwrap_or_default();

    let mut md = String::new();
    if !title.is_empty() {
        md.push_str("# ");
        md.push_str(&title);
        md.push_str("\n\n");
    }

    for h in doc.select(&h1_sel) {
        let txt = h.text().collect::<String>().trim().to_string();
        if !txt.is_empty() {
            md.push_str("## ");
            md.push_str(&txt);
            md.push_str("\n\n");
        }
    }

    let mut plain = String::new();
    for p in doc.select(&p_sel) {
        let txt = p.text().collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
        if txt.len() > 20 {
            plain.push_str(&txt);
            plain.push(' ');
            md.push_str(&txt);
            md.push_str("\n\n");
        }
    }

    let link_count = doc.select(&a_sel).count();

    ExtractedContent {
        title,
        plain_text: plain.trim().to_string(),
        clean_markdown: md.trim().to_string(),
        link_count,
    }
}
