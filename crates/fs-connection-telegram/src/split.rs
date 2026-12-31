//! The split rule: a text longer than the limit goes as several messages.
//!
//! Pattern: pure function. The cut is at the last line break or space inside the limit, else at the limit; no piece is empty and no
//! character is cut in two (the limit counts characters).

/// Cuts `text` into pieces of at most `limit` characters (`limit` is not zero).
#[must_use]
pub fn split_text(text: &str, limit: usize) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if rest.chars().count() <= limit {
            pieces.push(rest.to_owned());
            break;
        }
        let end = rest
            .char_indices()
            .nth(limit)
            .map_or(rest.len(), |(index, _)| index);
        let head = &rest[..end];
        let breaks_here = rest[end..].starts_with(['\n', ' ']);
        let cut = if breaks_here {
            end
        } else {
            head.rfind('\n')
                .or_else(|| head.rfind(' '))
                .filter(|at| *at > 0)
                .unwrap_or(end)
        };
        pieces.push(rest[..cut].to_owned());
        rest = rest[cut..].trim_start_matches(['\n', ' ']);
    }
    pieces
}
