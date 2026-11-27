pub fn stars(n: u32) -> String {
    let count = 1 << n;
    "*".repeat(count as usize)
}