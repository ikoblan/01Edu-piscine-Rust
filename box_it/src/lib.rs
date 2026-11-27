pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    s.split_whitespace()
        .map(|token| {
            let val = if let Some(stripped) = token.strip_suffix('k') {
                (stripped.parse::<f64>().unwrap() * 1000.0) as u32
            } else {
                token.parse::<f64>().unwrap() as u32
            };
            Box::new(val)
        })
        .collect()
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    a.into_iter().map(|b| *b).collect()
}