pub fn get_diamond(c: char) -> Vec<String> {
    let n = (c as u8 - b'A') as usize;
    let mut top_half = Vec::with_capacity(n + 1);

    for i in 0..=n {
        let ch = (b'A' + i as u8) as char;
        let outer = " ".repeat(n - i);
        
        if i == 0 {
            top_half.push(format!("{}A{}", outer, outer));
        } else {
            let inner = " ".repeat(2 * i - 1);
            top_half.push(format!("{}{}{}{}{}", outer, ch, inner, ch, outer));
        }
    }

    let mut diamond = top_half.clone();
    for i in (0..n).rev() {
        diamond.push(top_half[i].clone());
    }

    diamond
}