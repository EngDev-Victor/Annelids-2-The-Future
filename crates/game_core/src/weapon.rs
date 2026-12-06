use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
    Bazooka,
    Grenade,
    Shotgun,
    Dynamite,
    Mine,
    Rifle,
    Sniper,
    Flame,
    Laser,
    HomingMissile,
    // Future/custom weapons can be added without changing core systems drastically.
    Custom(u16),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: String,
    pub name: String,
    pub kind: WeaponKind,
    pub max_ammo: Option<u32>, // None = infinite
    pub explosion_radius: f32,
    pub damage: i32,
    pub projectile_speed: f32,
    pub gravity_scale: f32,
    pub fuse_seconds: Option<f32>,
    pub bounces: u8,
}

impl WeaponDef {
    pub fn bazooka() -> Self {
        Self {
            id: "bazooka".into(),
            name: "Bazooka".into(),
            kind: WeaponKind::Bazooka,
            max_ammo: None,
            explosion_radius: 42.0,
            damage: 45,
            projectile_speed: 520.0,
            gravity_scale: 1.0,
            fuse_seconds: None,
            bounces: 0,
        }
    }

    pub fn grenade() -> Self {
        Self {
            id: "grenade".into(),
            name: "Grenade".into(),
            kind: WeaponKind::Grenade,
            max_ammo: Some(5),
            explosion_radius: 48.0,
            damage: 50,
            projectile_speed: 460.0,
            gravity_scale: 1.0,
            fuse_seconds: Some(4.0),
            bounces: 2,
        }
    }

    pub fn shotgun() -> Self {
        Self {
            id: "shotgun".into(),
            name: "Shotgun".into(),
            kind: WeaponKind::Shotgun,
            max_ammo: Some(10),
            explosion_radius: 10.0,
            damage: 25,
            projectile_speed: 1100.0,
            gravity_scale: 0.1,
            fuse_seconds: None,
            bounces: 0,
        }
    }
}
