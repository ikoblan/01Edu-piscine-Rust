pub fn spell(mut n: u64) -> String {
    if n == 0 {
        return String::from("zero");
    }
    if n == 1_000_000 {
        return String::from("one million");
    }

    let ones = [
        "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen",
        "nineteen",
    ];

    let tens = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];

    let mut parts = Vec::new();

    if n >= 1_000 {
        let thousands = n / 1_000;
        parts.push(format!("{} thousand", spell(thousands)));
        n %= 1_000;
    }

    if n >= 100 {
        let hundreds = n / 100;
        parts.push(format!("{} hundred", ones[hundreds as usize]));
        n %= 100;
    }

    if n >= 20 {
        let t = n / 10;
        let rem = n % 10;
        if rem > 0 {
            parts.push(format!("{}-{}", tens[t as usize], ones[rem as usize]));
        } else {
            parts.push(tens[t as usize].to_string());
        }
    } else if n > 0 {
        parts.push(ones[n as usize].to_string());
    }

    parts.join(" ")
}