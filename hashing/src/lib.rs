use std::collections::HashMap;

pub fn mean(list: &[i32]) -> f64 {
    if list.is_empty() {
        return 0.0;
    }
    let sum: i32 = list.iter().sum();
    sum as f64 / list.len() as f64
}

pub fn median(list: &[i32]) -> i32 {
    if list.is_empty() {
        return 0;
    }
    let mut sorted = list.to_vec();
    sorted.sort();
    
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 {
        (sorted[mid - 1] + sorted[mid]) / 2
    } else {
        sorted[mid]
    }
}

pub fn mode(list: &[i32]) -> i32 {
    if list.is_empty() {
        return 0;
    }
    
    let mut counts = HashMap::new();
    for &num in list {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut max_key = list[0];
    let mut max_count = 0;

    for (&num, &count) in &counts {
        if count > max_count {
            max_count = count;
            max_key = num;
        }
    }

    max_key
}