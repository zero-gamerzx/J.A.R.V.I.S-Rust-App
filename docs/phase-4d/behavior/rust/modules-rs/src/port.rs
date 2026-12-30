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
pub fn matches(content: &str, q: &str) -> bool {
    count(q) > 0 && contains(content, q)
}
pub fn doc_match(title: &str, summary: &str, content: &str, q: &str) -> bool {
    [title, summary, content].iter().any(|s| contains(s, q))
}
pub fn js_chars(text: &str) -> usize {
    text.encode_utf16().count()
}
pub fn matches_doc(
    title: String,
    summary: String,
    content: String,
    q: String,
) -> Result<bool, String> {
    Ok(doc_match(&title, &summary, &content, &q))
}
pub fn chars(text: String) -> Result<f64, String> {
    Ok(js_chars(&text) as f64)
}
pub fn words(text: String) -> Result<f64, String> {
    Ok(count(&text) as f64)
}
