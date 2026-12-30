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
pub fn folder(info: String, kind: String) -> Result<bool, String> {
    Ok(is_folder(&info, &kind))
}
pub fn expanded(prev: String, id: String) -> Result<String, String> {
    Ok(toggle(&prev, &id))
}
pub fn leaf(path: String) -> Result<String, String> {
    Ok(basename(&path).into())
}
