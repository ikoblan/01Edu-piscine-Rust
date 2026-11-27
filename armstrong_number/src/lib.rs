pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let s = nb.to_string();
    let num_digits = s.len() as u32;

    let sum: u32 = s
        .chars()
        .filter_map(|c| c.to_digit(10))
        .try_fold(0u32, |acc, digit| acc.checked_add(digit.checked_pow(num_digits)?))?;

    if sum == nb {
        Some(nb)
    } else {
        None
    }
}