pub(crate) fn detect_delimiter(format: &str, content: &str) -> char {
    match format.trim().to_ascii_lowercase().as_str() {
        "tsv" | "tab" => '\t',
        "csv" => ',',
        _ => content
            .lines()
            .find(|line| !line.trim().is_empty())
            .map(|line| if line.contains('\t') { '\t' } else { ',' })
            .unwrap_or(','),
    }
}
