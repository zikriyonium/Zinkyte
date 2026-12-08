const AFFILIATE_SIGNALS: &[&str] = &[
    "best price on amazon",
    "affiliate disclosure",
    "click here to buy",
    "top 10 best",
    "check price",
];

pub fn compute_slop_score(plain_text: &str, link_count: usize) -> f32 {
    let words = plain_text.split_whitespace().count();
    if words < 40 {
        return 0.90; // Thin content
    }
    let lower = plain_text.to_ascii_lowercase();
    let affiliate_hits = AFFILIATE_SIGNALS
        .iter()
        .filter(|sig| lower.contains(**sig))
        .count();

    let link_density = link_count as f32 / words.max(1) as f32;
    let mut score = 0.0f32;
    if link_density > 0.25 {
        score += 0.45;
    }
    score += (affiliate_hits as f32) * 0.20;
    score.clamp(0.0, 1.0)
}
