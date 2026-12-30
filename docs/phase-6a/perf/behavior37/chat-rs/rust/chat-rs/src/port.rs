// ECMAScript whitespace includes BOM but excludes NEXT LINE.
fn space(c: char) -> bool {
    c == '\u{feff}' || (c != '\u{85}' && c.is_whitespace())
}

pub fn count(s: &str) -> usize {
    s.split(space).filter(|w| !w.is_empty()).count()
}

pub fn valid(title: &str, body: &str) -> bool {
    !title.trim_matches(space).is_empty() && !body.trim_matches(space).is_empty()
}

pub fn contains(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(&query.to_lowercase())
}
pub fn chat_matches(content: &str, q: &str) -> bool {
    count(q) > 0 && contains(content, q)
}
pub fn matches(content: String, q: String) -> Result<bool, String> {
    Ok(chat_matches(&content, &q))
}
