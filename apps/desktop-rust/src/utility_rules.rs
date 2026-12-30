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
#[cfg(test)]
pub fn matches(content: &str, q: &str) -> bool {
    count(q) > 0 && contains(content, q)
}
pub fn doc_match(title: &str, summary: &str, content: &str, q: &str) -> bool {
    [title, summary, content].iter().any(|s| contains(s, q))
}
pub fn js_chars(text: &str) -> usize {
    text.encode_utf16().count()
}
