pub fn delay(
    status: u16,
    after: Option<u64>,
    attempt: u8,
    elapsed: u64,
    started: bool,
) -> Option<u64> {
    if started || attempt >= 2 {
        return None;
    }
    let ms = match status {
        429 => after.filter(|x| *x <= 3000)?,
        0 | 500 | 502 | 503 | 504 | 529 => [400, 1200][attempt as usize],
        _ => return None,
    };
    (elapsed.saturating_add(ms) <= 6000).then_some(ms)
}
pub fn lower(effort: &str, error: &str) -> Option<&'static str> {
    let error = error.to_lowercase();
    if [
        "unrecognized request argument",
        "unsupported parameter",
        "unknown name",
        "extra inputs are not permitted",
        "unknown parameter",
    ]
    .iter()
    .any(|x| error.contains(x))
    {
        return None;
    }
    match effort {
        "none" => Some("minimal"),
        "minimal" => Some("low"),
        _ => None,
    }
}
pub fn gemini(model: &str) -> &'static str {
    let v = model
        .split("gemini-")
        .nth(1)
        .unwrap_or("")
        .split('-')
        .next()
        .unwrap_or("");
    let mut parts = v.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    match parts.next() {
        Some(4..) => "low",
        Some(3) if model.contains("flash") => {
            if parts.next().unwrap_or(0) >= 8 {
                "low"
            } else {
                "minimal"
            }
        }
        _ => "none",
    }
}
