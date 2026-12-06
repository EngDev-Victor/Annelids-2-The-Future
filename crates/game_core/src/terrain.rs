use glam::{IVec2, Vec2};
use serde::{Deserialize, Serialize};

/// Bitmap terrain: true = solid, false = empty.
/// This is the core of destructible Worms-like gameplay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Terrain {
    pub width: u32,
    pub height: u32,
    pub solid: Vec<u8>, // 1 = solid, 0 = empty
}

impl Terrain {
    pub fn new_empty(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            solid: vec![0; (width * height) as usize],
        }
    }

    pub fn new_flat(width: u32, height: u32, ground_y: u32) -> Self {
        let mut t = Self::new_empty(width, height);
        for y in ground_y..height {
            for x in 0..width {
                t.set_solid_xy(x, y, true);
            }
        }
        t
    }

    #[inline]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.width && (y as u32) < self.height
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> usize {
        (y * self.width + x) as usize
    }

    #[inline]
    pub fn is_solid(&self, x: i32, y: i32) -> bool {
        if !self.in_bounds(x, y) {
            // Out of bounds horizontally is empty; below bottom is solid to prevent falling forever.
            return y >= self.height as i32;
        }
        self.solid[self.idx(x as u32, y as u32)] != 0
    }

    #[inline]
    pub fn set_solid_xy(&mut self, x: u32, y: u32, solid: bool) {
        if x < self.width && y < self.height {
            let i = self.idx(x, y);
            self.solid[i] = if solid { 1 } else { 0 };
        }
    }

    pub fn carve_circle(&mut self, center: Vec2, radius: f32) {
        let r2 = radius * radius;
        let min_x = ((center.x - radius).floor() as i32).max(0);
        let max_x = ((center.x + radius).ceil() as i32).min(self.width as i32 - 1);
        let min_y = ((center.y - radius).floor() as i32).max(0);
        let max_y = ((center.y + radius).ceil() as i32).min(self.height as i32 - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - center.x;
                let dy = y as f32 + 0.5 - center.y;
                if dx * dx + dy * dy <= r2 {
                    self.set_solid_xy(x as u32, y as u32, false);
                }
            }
        }
    }

    /// Checks if a circle collides with solid terrain.
    pub fn collides_circle(&self, center: Vec2, radius: f32) -> bool {
        let r2 = radius * radius;
        let min_x = ((center.x - radius).floor() as i32).max(0);
        let max_x = ((center.x + radius).ceil() as i32).min(self.width as i32 - 1);
        let min_y = ((center.y - radius).floor() as i32).max(0);
        let max_y = ((center.y + radius).ceil() as i32).min(self.height as i32 - 1);
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                if !self.is_solid(x, y) {
                    continue;
                }
                let dx = x as f32 + 0.5 - center.x;
                let dy = y as f32 + 0.5 - center.y;
                if dx * dx + dy * dy <= r2 {
                    return true;
                }
            }
        }
        false
    }

    /// Returns a surface normal approximation around a point (for projectile bounce/settling).
    pub fn normal_at(&self, pos: Vec2, sample: i32) -> Vec2 {
        let mut n = Vec2::ZERO;
        let p = IVec2::new(pos.x.round() as i32, pos.y.round() as i32);
        for y in -sample..=sample {
            for x in -sample..=sample {
                if self.is_solid(p.x + x, p.y + y) {
                    n += Vec2::new(x as f32, y as f32);
                }
            }
        }
        if n.length_squared() < 0.0001 {
            Vec2::NEG_Y
        } else {
            n.normalize()
        }
    }
}
