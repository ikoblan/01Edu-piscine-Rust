fn edit_distance(s1: &str, s2: &str) -> usize {
    let s1 = s1.to_lowercase();
    let s2 = s2.to_lowercase();
    let len1 = s1.chars().count();
    let len2 = s2.chars().count();
    
    let v1: Vec<char> = s1.chars().collect();
    let v2: Vec<char> = s2.chars().collect();

    let mut matrix = vec![vec![0; len2 + 1]; len1 + 1];

    for i in 0..=len1 {
        matrix[i][0] = i;
    }
    for j in 0..=len2 {
        matrix[0][j] = j;
    }

    for i in 1..=len1 {
        for j in 1..=len2 {
            let cost = if v1[i - 1] == v2[j - 1] { 0 } else { 1 };
            matrix[i][j] = std::cmp::min(
                std::cmp::min(matrix[i - 1][j] + 1, matrix[i][j - 1] + 1),
                matrix[i - 1][j - 1] + cost,
            );
        }
    }

    matrix[len1][len2]
}

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    let is_valid = if compared.contains('_') {
        compared.chars().all(|c| c.is_alphanumeric() || c == '_')
    } else {
        compared.chars().all(|c| c.is_alphanumeric())
    };

    if !is_valid || compared.is_empty() {
        return None;
    }

    let distance = edit_distance(compared, expected);
    let expected_len = expected.chars().count() as f64;

    if expected_len == 0.0 {
        return None;
    }

    let similarity = ((expected_len - distance as f64) / expected_len) * 100.0;

    if similarity >= 50.0 {
        Some(format!("{}%", similarity.round() as i32))
    } else {
        None
    }
}