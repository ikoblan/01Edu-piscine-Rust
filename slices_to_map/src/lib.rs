use std::collections::HashMap;
use std::hash::Hash;

pub fn slices_to_map<T, U>(keys: &[T], values: &[U]) -> HashMap<T, U>
where
    T: Eq + Hash + Clone,
    U: Clone,
{
    keys.iter()
        .zip(values.iter())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}