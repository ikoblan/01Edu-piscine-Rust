pub mod boss;
pub mod member;

use boss::Boss;
use member::{Member, Role};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mob {
    pub name: String,
    pub boss: Boss,
    pub members: HashMap<String, Member>,
    pub cities: HashSet<String>,
    pub wealth: u64,
}

impl Mob {
    pub fn new(name: impl Into<String>, boss: Boss, wealth: u64) -> Self {
        Self {
            name: name.into(),
            boss,
            members: HashMap::new(),
            cities: HashSet::new(),
            wealth,
        }
    }

    pub fn recruit(&mut self, info: (&str, u32)) {
        let member = Member {
            role: Role::Associate,
            age: info.1,
        };
        self.members.insert(info.0.to_string(), member);
    }

    fn combat_score(&self) -> u32 {
        self.members
            .values()
            .map(|m| match m.role {
                Role::Underboss => 4,
                Role::Caporegime => 3,
                Role::Soldier => 2,
                Role::Associate => 1,
            })
            .sum()
    }

    pub fn attack(&mut self, other: &mut Mob) {
        let self_score = self.combat_score();
        let other_score = other.combat_score();

        let (loser, winner) = if self_score <= other_score {
            (self, other)
        } else {
            (other, self)
        };

        if !loser.members.is_empty() {
            let min_age = loser.members.values().map(|m| m.age).min().unwrap();
            let youngest_names: Vec<String> = loser
                .members
                .iter()
                .filter(|(_, m)| m.age == min_age)
                .map(|(name, _)| name.clone())
                .collect();
            for name in youngest_names {
                loser.members.remove(&name);
            }
        }

        if loser.members.is_empty() {
            winner.wealth += loser.wealth;
            loser.wealth = 0;
            let cities_to_take: Vec<String> = loser.cities.drain().collect();
            winner.cities.extend(cities_to_take);
        }
    }

    pub fn steal(&mut self, target: &mut Mob, amount: u64) {
        let actual_amount = std::cmp::min(target.wealth, amount);
        target.wealth -= actual_amount;
        self.wealth += actual_amount;
    }

    pub fn conquer_city(&mut self, others: &[&Mob], city: String) {
        let already_owned = others.iter().any(|m| m.cities.contains(&city)) || self.cities.contains(&city);
        if !already_owned {
            self.cities.insert(city);
        }
    }
}