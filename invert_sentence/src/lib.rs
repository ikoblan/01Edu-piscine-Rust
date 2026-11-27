pub fn invert_sentence(string: &str) -> String {
    enum Token {
        Whitespace(String),
        Word,
    }

    let mut tokens = Vec::new();
    let mut words = Vec::new();
    let chars: Vec<char> = string.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        if chars[i].is_whitespace() {
            let start = i;
            while i < chars.len() && chars[i].is_whitespace() {
                i += 1;
            }
            tokens.push(Token::Whitespace(chars[start..i].iter().collect()));
        } else {
            let start = i;
            while i < chars.len() && !chars[i].is_whitespace() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            tokens.push(Token::Word);
            words.push(word);
        }
    }

    words.reverse();
    let mut word_iter = words.into_iter();
    let mut result = String::new();

    for token in tokens {
        match token {
            Token::Whitespace(s) => result.push_str(&s),
            Token::Word => result.push_str(&word_iter.next().unwrap()),
        }
    }

    result
}