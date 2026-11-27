#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn swap(mut self, first: u8, second: u8) -> Color {
        if first == second {
            return self;
        }

        let swap_val = |val: &mut u8| {
            if *val == first {
                *val = second;
            } else if *val == second {
                *val = first;
            }
        };

        swap_val(&mut self.r);
        swap_val(&mut self.g);
        swap_val(&mut self.b);
        swap_val(&mut self.a);

        self
    }
}