pub fn rotate(input: &str, key: i8) -> String {
    let shift = ((key % 26) + 26) as u8 % 26;

    input
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() {
                let base = b'a';
                ((c as u8 - base + shift) % 26 + base) as char
            } else if c.is_ascii_uppercase() {
                let base = b'A';
                ((c as u8 - base + shift) % 26 + base) as char
            } else {
                c
            }
        })
        .collect()
}