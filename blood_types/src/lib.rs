use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
	A,
	AB,
	B,
	O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
	Positive,
	Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
	pub antigen: Antigen,
	pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
	type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
		let (antigen_str, rh_factor) = match s.split_at(s.len() - 1) {
			(a, "+") => (a, RhFactor::Positive),
			(a, "-") => (a, RhFactor::Negative),
			_ => return Err(()),
		};

		let antigen = match antigen_str {
			"A" => Antigen::A,
			"B" => Antigen::B,
			"AB" => Antigen::AB,
			"O" => Antigen::O,
			_ => return Err(()),
		};

		Ok(BloodType { antigen, rh_factor })
    }
}

impl fmt::Debug for BloodType {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		let antigen_str = match self.antigen {
			Antigen::A => "A",
			Antigen::B => "B",
			Antigen::AB => "AB",
			Antigen::O => "O",
		};
		let rh_str = match self.rh_factor {
			RhFactor::Positive => "+",
			RhFactor::Negative => "-",
		};
		write!(f, "{}{}", antigen_str, rh_str)
    }
}

impl BloodType {
	pub fn can_receive_from(self, other: Self) -> bool {
		let antigen_ok = match (self.antigen, other.antigen) {
			(Antigen::AB, _) => true,
			(Antigen::A, Antigen::A | Antigen::O) => true,
			(Antigen::B, Antigen::B | Antigen::O) => true,
			(Antigen::O, Antigen::O) => true,
			_ => false,
		};

		let rh_ok = match (self.rh_factor, other.rh_factor) {
			(RhFactor::Positive, _) => true,
			(RhFactor::Negative, RhFactor::Negative) => true,
			_ => false,
		};

		antigen_ok && rh_ok
	}

	pub fn all() -> Vec<Self> {
		let antigens = [Antigen::AB, Antigen::O, Antigen::A, Antigen::B];
		let rh_factors = [RhFactor::Positive, RhFactor::Negative];
		let mut list = Vec::new();
		for &antigen in &antigens {
			for &rh in &rh_factors {
				list.push(BloodType { antigen, rh_factor: rh });
			}
		}
		list
	}

	pub fn donors(self) -> Vec<Self> {
		Self::all()
			.into_iter()
			.filter(|&other| self.can_receive_from(other))
			.collect()
	}

	pub fn recipients(self) -> Vec<Self> {
		Self::all()
			.into_iter()
			.filter(|&other| other.can_receive_from(self))
			.collect()
	}
}