pub fn is_folder(info: &str, kind: &str) -> bool {
    info.starts_with("[DIR]") || kind == "directory"
}
pub fn toggle(prev: &str, id: &str) -> String {
    if prev == id { String::new() } else { id.into() }
}
pub fn basename(path: &str) -> &str {
    path.trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
}
