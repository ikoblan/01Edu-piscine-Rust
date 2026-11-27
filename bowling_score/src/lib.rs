#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    GameComplete,
}

pub struct BowlingGame {
    rolls: Vec<u32>,
}

fn is_complete(rolls: &[u32]) -> bool {
    let mut frame_count = 0;
    let mut i = 0;
    while i < rolls.len() && frame_count < 10 {
        if frame_count < 9 {
            if rolls[i] == 10 {
                i += 1;
            } else {
                if i + 1 < rolls.len() {
                    i += 2;
                } else {
                    return false;
                }
            }
        } else {
            let remaining = &rolls[i..];
            if remaining.is_empty() {
                return false;
            }
            if remaining[0] == 10 || (remaining.len() >= 2 && remaining[0] + remaining[1] == 10) {
                return remaining.len() >= 3;
            } else {
                return remaining.len() >= 2;
            }
        }
        frame_count += 1;
    }
    frame_count == 10
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame { rolls: Vec::new() }
    }

    pub fn roll(&mut self, pins: u32) -> Result<(), Error> {
        if pins > 10 {
            return Err(Error::NotEnoughPinsLeft);
        }
        if is_complete(&self.rolls) {
            return Err(Error::GameComplete);
        }

        // Determine current frame and position in frame
        let mut frame_count = 0;
        let mut i = 0;
        let mut in_second_roll = false;
        let mut first_roll_val = 0;

        while i < self.rolls.len() && frame_count < 9 {
            if self.rolls[i] == 10 {
                frame_count += 1;
                i += 1;
            } else {
                if i + 1 < self.rolls.len() {
                    i += 2;
                    frame_count += 1;
                } else {
                    // We are at the second roll of frame_count
                    first_roll_val = self.rolls[i];
                    in_second_roll = true;
                    i += 1;
                    break;
                }
            }
        }

        if frame_count < 9 && in_second_roll {
            if first_roll_val + pins > 10 {
                return Err(Error::NotEnoughPinsLeft);
            }
        } else if frame_count >= 9 {
            // 10th frame validation
            let f10 = &self.rolls[i..];
            if f10.len() == 1 {
                if f10[0] < 10 && f10[0] + pins > 10 {
                    return Err(Error::NotEnoughPinsLeft);
                }
            } else if f10.len() == 2 {
                if f10[0] == 10 {
                    // First roll was a strike, second roll is a fresh set of 10 pins
                    // If second roll < 10, third roll cannot exceed 10 - second roll UNLESS second roll was also 10? Wait, if f10[1] < 10, then pins + f10[1] > 10 is an error if they are part of the same frame/fill, but wait: after strike, the next two rolls are fill balls. Are they constrained by each other?
                    // Usually, if the first fill ball is not a strike, the second fill ball cannot exceed 10 - first fill ball.
                    if f10[1] < 10 && f10[1] + pins > 10 {
                        return Err(Error::NotEnoughPinsLeft);
                    }
                } else if f10[0] + f10[1] == 10 {
                    // Spare in 10th frame, third roll is a single fill ball out of 10 pins, so max 10, checked by pins > 10 at start.
                }
            }
        }

        self.rolls.push(pins);
        Ok(())
    }

    pub fn score(&self) -> Option<u32> {
        let mut total_score = 0;
        let mut i = 0;

        for frame in 0..10 {
            if i >= self.rolls.len() {
                return None;
            }

            if frame < 9 {
                if self.rolls[i] == 10 {
                    if i + 2 >= self.rolls.len() {
                        return None;
                    }
                    total_score += 10 + self.rolls[i + 1] + self.rolls[i + 2];
                    i += 1;
                } else {
                    if i + 1 >= self.rolls.len() {
                        return None;
                    }
                    let frame_score = self.rolls[i] + self.rolls[i + 1];
                    if frame_score == 10 {
                        if i + 2 >= self.rolls.len() {
                            return None;
                        }
                        total_score += 10 + self.rolls[i + 2];
                    } else {
                        total_score += frame_score;
                    }
                    i += 2;
                }
            } else {
                if i + 1 >= self.rolls.len() {
                    return None;
                }
                let r1 = self.rolls[i];
                let r2 = self.rolls[i + 1];
                if r1 == 10 || r1 + r2 == 10 {
                    if i + 2 >= self.rolls.len() {
                        return None;
                    }
                    let r3 = self.rolls[i + 2];
                    total_score += r1 + r2 + r3;
                    i += 3;
                } else {
                    total_score += r1 + r2;
                    i += 2;
                }
            }
        }

        if i != self.rolls.len() {
            return None;
        }

        Some(total_score)
    }
}