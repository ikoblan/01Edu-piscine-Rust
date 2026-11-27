pub fn talking(text: &str) -> &str {
    let text = text.trim();
    if text.is_empty() {
        return "Just say something!";
    }
    let has_letters = text.chars().any(|c| c.is_alphabetic());
    let is_yelling = has_letters && text.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase());
    let is_question = text.ends_with('?');

    match (is_yelling, is_question) {
        (true, true) => "Quiet, I am thinking!",
        (true, false) => "There is no need to yell, calm down!",
        (false, true) => "Sure.",
        (false, false) => "Interesting",
    }
}