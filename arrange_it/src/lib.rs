pub fn arrange_phrase(phrase: &str) -> String {
    let mut words: Vec<(usize, String)> = phrase
        .split_whitespace()
        .map(|word| {
            let mut pos = 0;
            let mut clean_word = String::with_capacity(word.len());

            for c in word.chars() {
                if c.is_ascii_digit() {
                    pos = c.to_digit(10).unwrap() as usize;
                } else {
                    clean_word.push(c);
                }
            }

            (pos, clean_word)
        })
        .collect();

    words.sort_by_key(|&(pos, _)| pos);

    words
        .into_iter()
        .map(|(_, word)| word)
        .collect::<Vec<_>>()
        .join(" ")
}