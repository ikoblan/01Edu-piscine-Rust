#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Rank {
    Ace,
    Number(u8),
    Jack,
    Queen,
    King,
}

impl Suit {
    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Suit::Club,
            _ => Suit::Heart,
        }
    }

    pub fn random() -> Suit {
        let dummy = 0;
        let ptr = &dummy as *const i32 as usize;
        let val = ((ptr % 4) + 1) as u8;
        Self::translate(val)
    }
}

impl Rank {
    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            2..=10 => Rank::Number(value),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => Rank::Ace,
        }
    }

    pub fn random() -> Rank {
        let dummy = 0;
        let ptr = &dummy as *const i32 as usize;
        let val = (((ptr / 4) % 13) + 1) as u8;
        Self::translate(val)
    }
}

#[derive(Debug, PartialEq)]
pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    matches!((&card.suit, &card.rank), (Suit::Spade, Rank::Ace))
}