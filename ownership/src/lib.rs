pub fn first_subword(mut s: String) -> String {
    let mut end = s.len();

    for (idx, c) in s.char_indices() {
        if c == '_' {
            end = idx;
            break;
        } else if idx > 0 && c.is_uppercase() {
            end = idx;
            break;
        }
    }

    s.truncate(end);
    s
}