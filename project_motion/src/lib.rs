#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct ThrownObject {
    initial_position: Vec2,
    initial_velocity: Vec2,
    elapsed: f64,
}

impl ThrownObject {
    pub fn new(position: Vec2, velocity: Vec2) -> Self {
        ThrownObject {
            initial_position: position,
            initial_velocity: velocity,
            elapsed: 0.0,
        }
    }
}

impl Iterator for ThrownObject {
    type Item = (Vec2, Vec2);

    fn next(&mut self) -> Option<Self::Item> {
        // Increment elapsed time by 1 second for each step
        self.elapsed += 1.0;
        let t = self.elapsed;

        const G: f64 = 9.8;

        // Calculate new position using physics formulas
        // x = x0 + vx0 * t
        // y = y0 + vy0 * t - 0.5 * g * t^2
        let x = self.initial_position.x + self.initial_velocity.x * t;
        let y = self.initial_position.y + self.initial_velocity.y * t - 0.5 * G * t * t;

        // Calculate new velocity
        // vx = vx0
        // vy = vy0 - g * t
        let vx = self.initial_velocity.x;
        let vy = self.initial_velocity.y - G * t;

        let position = Vec2 { x, y };
        let velocity = Vec2 { x: vx, y: vy };

        // If the object has reached or passed the floor (y <= 0), stop iteration
        if position.y <= 0.0 {
            None
        } else {
            Some((position, velocity))
        }
    }
}