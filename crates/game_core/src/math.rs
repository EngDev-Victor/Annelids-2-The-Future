use glam::Vec2;

pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const GRAVITY: f32 = 720.0; // px/s^2, tuned for Worms-like feel

pub fn clamp_angle_deg(mut deg: f32) -> f32 {
    while deg > 180.0 {
        deg -= 360.0;
    }
    while deg < -180.0 {
        deg += 360.0;
    }
    deg
}

pub fn vec2_from_angle_deg(deg: f32) -> Vec2 {
    let r = deg.to_radians();
    Vec2::new(r.cos(), -r.sin()) // screen y grows downward
}
