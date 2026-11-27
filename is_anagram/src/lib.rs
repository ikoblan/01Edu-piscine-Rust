pub fn is_anagram(s1: &str, s2: &str) -> bool {
let s1_lower = s1.to_lowercase();
    let s2_lower = s2.to_lowercase();

    let mut chars1: Vec<char> = s1_lower.chars().collect();
    let mut chars2: Vec<char> = s2_lower.chars().collect();

    if chars1.len() != chars2.len() {
        return false;
    }

    chars1.sort_unstable();
    chars2.sort_unstable();

    chars1 == chars2
}