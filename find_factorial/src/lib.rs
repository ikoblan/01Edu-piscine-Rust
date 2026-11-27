pub fn factorial(num: u64) -> u64 {
    if num == 1 || num == 0 {
        return 1;
    }
    let mut product = 1;
    for i in 2..=num {
        product*= i;
    }
    product
}