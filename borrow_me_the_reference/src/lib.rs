pub fn delete_and_backspace(s: &mut String) {
    let mut result = String::new();
    let mut skip_next = 0;

    for c in s.chars() {
        if skip_next > 0 && c != '+' && c != '-' {
            skip_next -= 1;
            continue;
        }

        match c {
            '-' => {
                result.pop();
            }
            '+' => {
                skip_next += 1;
            }
            _ => {
                result.push(c);
            }
        }
    }

    *s = result;
}

pub fn do_operations(v: &mut [String]) {
    for expr in v.iter_mut() {
        if let Some(idx) = expr.find('+') {
            let left: i32 = expr[..idx].parse().unwrap();
            let right: i32 = expr[idx + 1..].parse().unwrap();
            *expr = (left + right).to_string();
        } else if let Some(idx) = expr.find('-') {
            let left: i32 = expr[..idx].parse().unwrap();
            let right: i32 = expr[idx + 1..].parse().unwrap();
            *expr = (left - right).to_string();
        }
    }
}