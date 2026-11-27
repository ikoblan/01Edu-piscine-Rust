pub fn initials(names: Vec<&str>) -> Vec<String> {
    names
        .into_iter()
        .map(|name| {
            let mut result = String::new();
            for part in name.split_whitespace() {
                if let Some(c) = part.chars().next() {
                    if !result.is_empty() {
                        result.push(' ');
                    }
                    result.push(c);
                    result.push('.');
                }
            }
            result
        })
        .collect()
}