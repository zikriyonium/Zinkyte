use sha2::{Digest, Sha256};

pub fn simhash64(text: &str) -> u64 {
    let mut weights = [0i32; 64];
    for token in text.split_whitespace() {
        let norm = token.trim_matches(|c: char| !c.is_alphanumeric()).to_ascii_lowercase();
        if norm.len() < 3 {
            continue;
        }
        let mut hasher = Sha256::new();
        hasher.update(norm.as_bytes());
        let digest = hasher.finalize();
        let h = u64::from_be_bytes(digest[0..8].try_into().unwrap());

        for (i, w) in weights.iter_mut().enumerate() {
            if (h >> i) & 1 == 1 {
                *w += 1;
            } else {
                *w -= 1;
            }
        }
    }

    let mut out = 0u64;
    for (i, &w) in weights.iter().enumerate() {
        if w > 0 {
            out |= 1u64 << i;
        }
    }
    out
}

pub fn is_near_duplicate(a: u64, b: u64) -> bool {
    (a ^ b).count_ones() <= 3
}
