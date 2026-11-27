#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    I = 1,
    V = 5,
    X = 10,
    L = 50,
    C = 100,
    D = 500,
    M = 1000,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut n: u32) -> Self {
        let mut digits = Vec::new();
        let values = [
            (1000, vec![RomanDigit::M]),
            (900, vec![RomanDigit::C, RomanDigit::M]),
            (500, vec![RomanDigit::D]),
            (400, vec![RomanDigit::C, RomanDigit::D]),
            (100, vec![RomanDigit::C]),
            (90, vec![RomanDigit::X, RomanDigit::C]),
            (50, vec![RomanDigit::L]),
            (40, vec![RomanDigit::X, RomanDigit::L]),
            (10, vec![RomanDigit::X]),
            (9, vec![RomanDigit::I, RomanDigit::X]),
            (5, vec![RomanDigit::V]),
            (4, vec![RomanDigit::I, RomanDigit::V]),
            (1, vec![RomanDigit::I]),
        ];

        for (val, syms) in values {
            while n >= val {
                digits.extend(syms.clone());
                n -= val;
            }
        }

        RomanNumber(digits)
    }
}

impl Iterator for RomanNumber {
    type Item = RomanNumber;

    fn next(&mut self) -> Option<Self::Item> {
        let mut val = 0;
        let mut i = 0;
        let digits = &self.0;
        while i < digits.len() {
            let curr = match digits[i] {
                RomanDigit::I => 1,
                RomanDigit::V => 5,
                RomanDigit::X => 10,
                RomanDigit::L => 50,
                RomanDigit::C => 100,
                RomanDigit::D => 500,
                RomanDigit::M => 1000,
            };
            if i + 1 < digits.len() {
                let next_val = match digits[i + 1] {
                    RomanDigit::I => 1,
                    RomanDigit::V => 5,
                    RomanDigit::X => 10,
                    RomanDigit::L => 50,
                    RomanDigit::C => 100,
                    RomanDigit::D => 500,
                    RomanDigit::M => 1000,
                };
                if curr < next_val {
                    val += next_val - curr;
                    i += 2;
                    continue;
                }
            }
            val += curr;
            i += 1;
        }

        val += 1;

        *self = RomanNumber::from(val as u32);
        Some(self.clone())
    }
}