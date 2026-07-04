//! Offline icon matching heuristics.

/// Returns a simple two-letter fallback label for a service name.
pub fn fallback_label(service: &str) -> String {
    let letters: String = service
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .take(2)
        .collect();
    if letters.is_empty() {
        "2F".to_string()
    } else {
        letters.to_ascii_uppercase()
    }
}
