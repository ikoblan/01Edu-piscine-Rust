pub fn solve_board(minefield: &[&str]) -> Vec<String> {
    let height = minefield.len();
    if height == 0 {
        return Vec::new();
    }

    let width = minefield[0].len();
    let mut result = Vec::with_capacity(height);

    for r in 0..height {
        let mut row_str = String::with_capacity(width);
        let row_bytes = minefield[r].as_bytes();

        for c in 0..width {
            if row_bytes[c] == b'*' {
                row_str.push('*');
                continue;
            }

            let mut count = 0;
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }

                    let nr = r as isize + dr;
                    let nc = c as isize + dc;

                    if nr >= 0 && nr < height as isize && nc >= 0 && nc < width as isize {
                        if minefield[nr as usize].as_bytes()[nc as usize] == b'*' {
                            count += 1;
                        }
                    }
                }
            }

            if count > 0 {
                row_str.push_str(&count.to_string());
            } else {
                row_str.push(' ');
            }
        }

        result.push(row_str);
    }

    result
}
