mod mall;
pub use mall::*;
use std::collections::HashMap;

pub fn biggest_store(mall: &Mall) -> (&str, &Store) {
    mall.floors
        .values()
        .flat_map(|f| f.stores.iter())
        .max_by_key(|(_, s)| s.square_meters)
        .map(|(name, store)| (name.as_str(), store))
        .unwrap()
}

pub fn highest_paid_employee(mall: &Mall) -> Vec<(&str, Employee)> {
    let employees: Vec<(&str, Employee)> = mall
        .floors
        .values()
        .flat_map(|f| f.stores.values())
        .flat_map(|s| s.employees.iter())
        .map(|(name, emp)| (name.as_str(), *emp))
        .collect();

    if employees.is_empty() {
        return vec![];
    }

    let max_salary = employees
        .iter()
        .map(|(_, emp)| emp.salary)
        .fold(0.0, f64::max);

    employees
        .into_iter()
        .filter(|(_, emp)| (emp.salary - max_salary).abs() < 1e-6)
        .collect()
}

pub fn nbr_of_employees(mall: &Mall) -> usize {
    let store_employees: usize = mall
        .floors
        .values()
        .map(|f| f.stores.values().map(|s| s.employees.len()).sum::<usize>())
        .sum();
    store_employees + mall.guards.len()
}

pub fn check_for_securities(mall: &mut Mall, available_guards: HashMap<String, Guard>) {
    let total_sqm: u64 = mall.floors.values().map(|f| f.size_limit).sum();
    let required_guards = ((total_sqm as f64) / 200.0).ceil() as usize;

    if mall.guards.len() < required_guards {
        let needed = required_guards - mall.guards.len();
        let mut sorted_guards: Vec<(String, Guard)> = available_guards.into_iter().collect();
        sorted_guards.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, guard) in sorted_guards.into_iter().take(needed) {
            mall.guards.insert(name, guard);
        }
    }
}

pub fn cut_or_raise(mall: &mut Mall) {
    for floor in mall.floors.values_mut() {
        for store in floor.stores.values_mut() {
            for employee in store.employees.values_mut() {
                let hours = employee.working_hours.1 as i32 - employee.working_hours.0 as i32;
                if hours >= 10 {
                    employee.salary = employee.salary * 11.0 / 10.0;
                } else {
                    employee.salary = employee.salary * 9.0 / 10.0;
                }
            }
        }
    }
}