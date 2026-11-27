pub fn markdown_to_html(s: &str) -> String {
    let s = s.replace("\r\n", "\n");
    let raw_lines: Vec<&str> = s.split('\n').collect();
    
    let mut output_lines = Vec::new();
    let mut in_bold = false;
    let mut bold_buffer = Vec::new();

    for raw_line in raw_lines {
        let trimmed = raw_line.trim();

        if in_bold {
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.contains("**") {
                bold_buffer.push(trimmed.to_string());
                in_bold = false;
                
                let mut full_text = bold_buffer.join("\n");
                if full_text.starts_with("**") {
                    full_text = full_text[2..].to_string();
                }
                if full_text.ends_with("**") {
                    full_text.truncate(full_text.len() - 2);
                }
                
                output_lines.push(format!("<strong>{}</strong>", parse_inline(&full_text)));
                bold_buffer.clear();
            } else {
                bold_buffer.push(trimmed.to_string());
            }
        } else {
            if trimmed == "****" {
                output_lines.push("<hr />".to_string());
            } else if trimmed.starts_with("# ") {
                let content = parse_inline(&trimmed[2..]);
                output_lines.push(format!("<h1>{}</h1>", content));
            } else if trimmed.starts_with("## ") {
                let content = parse_inline(&trimmed[3..]);
                output_lines.push(format!("<h2>{}</h2>", content));
            } else if trimmed.starts_with("### ") {
                let content = parse_inline(&trimmed[4..]);
                output_lines.push(format!("<h3>{}</h3>", content));
            } else if trimmed.starts_with("> ") {
                let content = parse_inline(&trimmed[2..]);
                output_lines.push(format!("<blockquote>{}</blockquote>", content));
            } else if trimmed.is_empty() {
                continue;
            } else {
                if trimmed.starts_with("**") && !trimmed[2..].contains("**") {
                    in_bold = true;
                    bold_buffer.push(trimmed.to_string());
                } else if trimmed.starts_with("**") && trimmed.ends_with("**") && trimmed.len() >= 4 {
                    let content = &trimmed[2..trimmed.len()-2];
                    output_lines.push(format!("<strong>{}</strong>", parse_inline(content)));
                } else {
                    output_lines.push(parse_inline(trimmed));
                }
            }
        }
    }

    output_lines.join("\n")
}

fn parse_inline(s: &str) -> String {
    let mut result = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '*' && chars[i+1] == '*' {
            let mut j = i + 2;
            let mut found = false;
            while j + 1 < chars.len() {
                if chars[j] == '*' && chars[j+1] == '*' {
                    found = true;
                    break;
                }
                j += 1;
            }
            if found {
                let inner: String = chars[i+2..j].iter().collect();
                result.push_str("<strong>");
                result.push_str(&parse_inline(&inner));
                result.push_str("</strong>");
                i = j + 2;
            } else {
                result.push(chars[i]);
                i += 1;
            }
        } else if chars[i] == '*' {
            let mut j = i + 1;
            let mut found = false;
            while j < chars.len() {
                if chars[j] == '*' {
                    found = true;
                    break;
                }
                j += 1;
            }
            if found {
                let inner: String = chars[i+1..j].iter().collect();
                result.push_str("<em>");
                result.push_str(&parse_inline(&inner));
                result.push_str("</em>");
                i = j + 1;
            } else {
                result.push(chars[i]);
                i += 1;
            }
        } else {
            result.push(chars[i]);
            i += 1;
        }
    }
    result
}