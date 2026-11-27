pub fn collatz(n: u64) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let mut current = n;
    let mut steps = 0;
    while current != 1 {
        current = if current % 2 == 0 {
            current / 2
        } else {
            current.checked_mul(3)?.checked_add(1)?
        };
        steps += 1;
    }
    Some(steps)
}