use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{math::GRAVITY, weapon::WeaponDef, ProjectileId, WormId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    pub id: ProjectileId,
    pub owner: WormId,
    pub weapon_id: String,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub explosion_radius: f32,
    pub damage: i32,
    pub gravity_scale: f32,
    pub fuse_seconds: Option<f32>,
    pub bounces_left: u8,
    pub alive: bool,
}

impl Projectile {
    pub fn from_weapon(id: ProjectileId, owner: WormId, def: &WeaponDef, pos: Vec2, dir: Vec2) -> Self {
        let dir = if dir.length_squared() > 0.0 { dir.normalize() } else { Vec2::X };
        Self {
            id,
            owner,
            weapon_id: def.id.clone(),
            pos,
            vel: dir * def.projectile_speed,
            radius: 3.0,
            explosion_radius: def.explosion_radius,
            damage: def.damage,
            gravity_scale: def.gravity_scale,
            fuse_seconds: def.fuse_seconds,
            bounces_left: def.bounces,
            alive: true,
        }
    }

    pub fn step(&mut self, dt: f32) {
        if !self.alive {
            return;
        }
        self.vel.y += GRAVITY * self.gravity_scale * dt;
        self.pos += self.vel * dt;
        if let Some(f) = self.fuse_seconds.as_mut() {
            *f -= dt;
            if *f <= 0.0 {
                self.alive = false;
            }
        }
    }
}
