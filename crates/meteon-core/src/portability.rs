/// Escape HTML special characters for safe offline HTML export.
pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Export a page title and Markdown body to a clean standalone offline HTML file.
pub fn export_page_html(title: &str, markdown: &str) -> String {
    let mut body = String::new();
    for line in markdown.lines() {
        if let Some(h) = line.strip_prefix("### ") {
            body.push_str(&format!("<h3>{}</h3>\n", escape_html(h)));
        } else if let Some(h) = line.strip_prefix("## ") {
            body.push_str(&format!("<h2>{}</h2>\n", escape_html(h)));
        } else if let Some(h) = line.strip_prefix("# ") {
            body.push_str(&format!("<h1>{}</h1>\n", escape_html(h)));
        } else if let Some(item) = line.strip_prefix("- [x] ") {
            body.push_str(&format!("<p>&#9745; {}</p>\n", escape_html(item)));
        } else if let Some(item) = line.strip_prefix("- [ ] ") {
            body.push_str(&format!("<p>&#9744; {}</p>\n", escape_html(item)));
        } else if let Some(item) = line.strip_prefix("- ") {
            body.push_str(&format!("<li>{}</li>\n", escape_html(item)));
        } else if let Some(q) = line.strip_prefix("> ") {
            body.push_str(&format!("<blockquote>{}</blockquote>\n", escape_html(q)));
        } else if line.trim() == "---" {
            body.push_str("<hr/>\n");
        } else if !line.trim().is_empty() {
            body.push_str(&format!("<p>{}</p>\n", escape_html(line)));
        }
    }
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\"><title>{}</title></head><body>\n<h1>{}</h1>\n{body}</body></html>\n",
        escape_html(title),
        escape_html(title),
    )
}

/// RFC-4180 CSV parser supporting quoted commas, newlines, and escaped quotes.
pub fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut chars = input.chars().peekable();
    let mut in_quotes = false;
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cell.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cell.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut cell));
                }
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut cell));
                    if row.iter().any(|s| !s.is_empty()) {
                        rows.push(std::mem::take(&mut row));
                    } else {
                        row.clear();
                    }
                }
                _ => cell.push(c),
            }
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_export_escapes_script_and_csv_handles_quotes() {
        let html = export_page_html("<script>", "## Heading\n- item");
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(html.contains("<h2>Heading</h2>"));

        let csv = parse_csv("Name,Note\n\"Tokyo, JP\",\"Said \"\"Hi\"\"\"\n");
        assert_eq!(csv.len(), 2);
        assert_eq!(csv[1][0], "Tokyo, JP");
        assert_eq!(csv[1][1], "Said \"Hi\"");
    }
}
