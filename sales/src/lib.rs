#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item<'a>(pub &'a str, pub f64);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Store<'a, const N: usize> {
    pub products: [Item<'a>; N],
}

impl<'a, const N: usize> Store<'a, N> {
    pub const fn new(products: [Item<'a>; N]) -> Self {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart<'a> {
    pub items: Vec<Item<'a>>,
}

impl<'a> Cart<'a> {
    pub fn new() -> Self {
        Cart { items: Vec::new() }
    }

    pub fn insert_item_by_name<const N: usize>(&mut self, s: &Store<'a, N>, name: &str) -> Result<(), ()> {
        for product in &s.products {
            if product.0 == name {
                self.items.push(*product);
                return Ok(());
            }
        }
        Err(())
    }

    pub fn generate_receipt(&self) -> Vec<f64> {
        if self.items.is_empty() {
            return Vec::new();
        }

        let mut items = self.items.clone();
        items.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());

        let n = items.len();
        let k = n / 3;

        let total_orig: f64 = items.iter().map(|item| item.1).sum();
        let total_disc: f64 = items.iter().skip(k).map(|item| item.1).sum();

        let factor = if total_orig == 0.0 {
            1.0
        } else {
            total_disc / total_orig
        };

        items
            .into_iter()
            .map(|item| (item.1 * factor * 100.0).round() / 100.0)
            .collect()
    }
}