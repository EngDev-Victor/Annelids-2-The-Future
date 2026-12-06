use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{TeamId, WormId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WormState {
    Idle,
    Walking,
    Falling,
    Dead,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Worm {
    pub id: WormId,
    pub team: TeamId,
    pub name: String,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub health: i32,
    pub aim_deg: f32, // 0 = right, 90 = up
    pub facing: i8,   // -1 left, 1 right
    pub state: WormState,
    pub on_ground: bool,
}

impl Worm {
    pub fn new(id: WormId, team: TeamId, name: impl Into<String>, pos: Vec2) -> Self {
        Self {
            id,
            team,
            name: name.into(),
            pos,
            vel: Vec2::ZERO,
            radius: 6.0,
            health: 100,
            aim_deg: 30.0,
            facing: 1,
            state: WormState::Idle,
            on_ground: false,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.health > 0 && self.state != WormState::Dead
    }

    pub fn apply_damage(&mut self, dmg: i32) {
        if !self.is_alive() {
            return;
        }
        self.health -= dmg.max(0);
        if self.health <= 0 {
            self.health = 0;
            self.state = WormState::Dead;
            self.vel = Vec2::ZERO;
        }
    }
}
