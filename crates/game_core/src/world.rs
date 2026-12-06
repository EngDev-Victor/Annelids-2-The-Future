use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::{
    math::{vec2_from_angle_deg, FIXED_DT, GRAVITY},
    projectile::Projectile,
    terrain::Terrain,
    weapon::WeaponDef,
    worm::{Worm, WormState},
    ProjectileId, WormId,
};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InputFrame {
    pub move_x: f32,      // -1..1
    pub aim_delta_deg: f32,
    pub jump: bool,
    pub fire: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldConfig {
    pub width: u32,
    pub height: u32,
    pub walk_speed: f32,
    pub jump_impulse: f32,
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            walk_speed: 90.0,
            jump_impulse: 280.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplosionEvent {
    pub pos: Vec2,
    pub radius: f32,
    pub damage: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct World {
    pub config: WorldConfig,
    pub terrain: Terrain,
    pub worms: Vec<Worm>,
    pub projectiles: Vec<Projectile>,
    pub gravity: f32,
    pub tick: u64,
    next_projectile_id: u32,
    pub pending_explosions: Vec<ExplosionEvent>,
}

impl World {
    pub fn new(config: WorldConfig) -> Self {
        let terrain = Terrain::new_flat(config.width, config.height, config.height * 2 / 3);
        Self {
            config,
            terrain,
            worms: Vec::new(),
            projectiles: Vec::new(),
            gravity: GRAVITY,
            tick: 0,
            next_projectile_id: 1,
            pending_explosions: Vec::new(),
        }
    }

    pub fn add_worm(&mut self, worm: Worm) {
        self.worms.push(worm);
    }

    pub fn worm_mut(&mut self, id: WormId) -> Option<&mut Worm> {
        self.worms.iter_mut().find(|w| w.id == id)
    }

    pub fn worm(&self, id: WormId) -> Option<&Worm> {
        self.worms.iter().find(|w| w.id == id)
    }

    pub fn spawn_projectile(&mut self, owner: WormId, def: &WeaponDef, pos: Vec2, dir: Vec2) {
        let id = ProjectileId(self.next_projectile_id);
        self.next_projectile_id += 1;
        self.projectiles.push(Projectile::from_weapon(id, owner, def, pos, dir));
    }

    pub fn fire_weapon(&mut self, owner: WormId, def: &WeaponDef) {
        let Some(worm) = self.worm(owner).cloned() else { return; };
        if !worm.is_alive() {
            return;
        }
        let dir = vec2_from_angle_deg(worm.aim_deg);
        let muzzle = worm.pos + dir * (worm.radius + 8.0);
        self.spawn_projectile(owner, def, muzzle, dir);
    }

    /// Advance simulation by one fixed tick. `inputs` are keyed by worm index (simple MVP).
    pub fn step(&mut self, inputs: &[(WormId, InputFrame)]) {
        self.tick += 1;
        self.pending_explosions.clear();

        // Apply inputs
        let walk_speed = self.config.walk_speed;
        let jump_impulse = self.config.jump_impulse;
        for (worm_id, input) in inputs {
            let Some(w) = self.worm_mut(*worm_id) else { continue; };
            if !w.is_alive() {
                continue;
            }
            w.aim_deg = (w.aim_deg + input.aim_delta_deg).clamp(-85.0, 85.0);
            if input.move_x.abs() > 0.01 {
                w.facing = if input.move_x < 0.0 { -1 } else { 1 };
                w.vel.x = input.move_x.clamp(-1.0, 1.0) * walk_speed;
                if w.on_ground {
                    w.state = WormState::Walking;
                }
            } else if w.on_ground {
                w.vel.x = 0.0;
                w.state = WormState::Idle;
            }
            if input.jump && w.on_ground {
                w.vel.y = -jump_impulse;
                w.on_ground = false;
                w.state = WormState::Falling;
            }
        }

        // Worm physics (simple)
        for i in 0..self.worms.len() {
            let mut w = self.worms[i].clone();
            if !w.is_alive() {
                continue;
            }
            // gravity
            if !w.on_ground {
                w.vel.y += self.gravity * FIXED_DT;
            }
            // integrate horizontal
            let next_x = Vec2::new(w.pos.x + w.vel.x * FIXED_DT, w.pos.y);
            if !self.terrain.collides_circle(next_x, w.radius) {
                w.pos.x = next_x.x;
            } else {
                // try step-up
                let step_up = Vec2::new(next_x.x, next_x.y - 6.0);
                if !self.terrain.collides_circle(step_up, w.radius) {
                    w.pos = step_up;
                } else {
                    w.vel.x = 0.0;
                }
            }
            // integrate vertical
            let next_y = Vec2::new(w.pos.x, w.pos.y + w.vel.y * FIXED_DT);
            if !self.terrain.collides_circle(next_y, w.radius) {
                w.pos.y = next_y.y;
                w.on_ground = false;
            } else if w.vel.y > 0.0 {
                // landing
                w.vel.y = 0.0;
                w.on_ground = true;
                if w.vel.x.abs() < 0.1 {
                    w.state = WormState::Idle;
                }
            } else {
                // hit ceiling
                w.vel.y = 0.0;
            }

            // out of bounds / water line at bottom
            if w.pos.y > self.config.height as f32 + 200.0 {
                w.apply_damage(9999);
            }

            self.worms[i] = w;
        }

        // Projectiles
        for i in 0..self.projectiles.len() {
            let mut p = self.projectiles[i].clone();
            if !p.alive {
                continue;
            }
            p.step(FIXED_DT);
            // collide terrain
            if self.terrain.collides_circle(p.pos, p.radius) {
                if p.bounces_left > 0 {
                    p.bounces_left -= 1;
                    let n = self.terrain.normal_at(p.pos, 3);
                    p.vel = p.vel - 2.0 * p.vel.dot(n) * n * 0.5;
                    p.pos += n * 2.0;
                } else {
                    p.alive = false;
                    self.pending_explosions.push(ExplosionEvent {
                        pos: p.pos,
                        radius: p.explosion_radius,
                        damage: p.damage,
                    });
                }
            }
            // collide worm (direct hit simple)
            if p.alive {
                for w in &self.worms {
                    if !w.is_alive() || w.id == p.owner { continue; }
                    if w.pos.distance(p.pos) <= w.radius + p.radius {
                        p.alive = false;
                        self.pending_explosions.push(ExplosionEvent {
                            pos: p.pos,
                            radius: p.explosion_radius,
                            damage: p.damage,
                        });
                        break;
                    }
                }
            }
            // fuse expiry
            if !p.alive && p.fuse_seconds.is_some() && p.explosion_radius > 0.0 {
                // If died by fuse, explode
                self.pending_explosions.push(ExplosionEvent {
                    pos: p.pos,
                    radius: p.explosion_radius,
                    damage: p.damage,
                });
            }
            // out of bounds
            if p.pos.x < -200.0 || p.pos.x > self.config.width as f32 + 200.0 || p.pos.y > self.config.height as f32 + 400.0 {
                p.alive = false;
            }
            self.projectiles[i] = p;
        }

        // Apply explosions
        let explosions = self.pending_explosions.clone();
        for ex in &explosions {
            self.terrain.carve_circle(ex.pos, ex.radius);
            for w in &mut self.worms {
                if !w.is_alive() {
                    continue;
                }
                let d = w.pos.distance(ex.pos);
                if d <= ex.radius + w.radius {
                    let t = (1.0 - (d / (ex.radius + w.radius)).clamp(0.0, 1.0)).max(0.0);
                    let dmg = ((ex.damage as f32) * (0.35 + 0.65 * t)).round() as i32;
                    w.apply_damage(dmg);
                    // knockback
                    let dir = (w.pos - ex.pos).normalize_or_zero();
                    w.vel += dir * (250.0 * t) + Vec2::new(0.0, -120.0 * t);
                    w.on_ground = false;
                    if w.is_alive() {
                        w.state = WormState::Falling;
                    }
                }
            }
        }

        self.projectiles.retain(|p| p.alive);
    }
}
