pub fn is_luhn_formula(code: &str) -> bool {
    let mut sum = 0;
    let mut len = 0;
    let mut is_second = false;

    for c in code.chars().rev() {
        if c == ' ' {
            continue;
        }

        if let Some(digit) = c.to_digit(10) {
            len += 1;
            let mut val = digit;

            if is_second {
                val *= 2;
                if val > 9 {
                    val -= 9;
                }
            }

            sum += val;
            is_second = !is_second;
        } else {
            return false;
        }
    }

    len > 1 && sum % 10 == 0
}