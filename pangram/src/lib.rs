pub fn is_pangram(s: &str) -> bool {
    let mut letters = 0u32;
    for c in s.to_ascii_lowercase().chars() {
        if c >= 'a' && c <= 'z' {
            letters |= 1 << (c as u8 - b'a');
        }
    }
    letters == (1 << 26) - 1
}