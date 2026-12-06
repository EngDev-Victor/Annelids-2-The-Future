use game_core::{vec2_from_angle_deg, InputFrame, TeamId, WeaponDef, World, WorldConfig, Worm, WormId};
use glam::Vec2;

#[test]
fn bazooka_shot_explodes_and_damages_worm() {
    let mut world = World::new(WorldConfig {
        width: 800,
        height: 600,
        ..WorldConfig::default()
    });
    world.add_worm(Worm::new(WormId(1), TeamId(0), "P1", Vec2::new(100.0, 350.0)));
    world.add_worm(Worm::new(WormId(2), TeamId(1), "P2", Vec2::new(220.0, 350.0)));

    // Aim roughly to the right
    if let Some(w) = world.worm_mut(WormId(1)) {
        w.aim_deg = 0.0;
        w.pos = Vec2::new(100.0, 380.0);
    }
    // Place target on ground level
    if let Some(w) = world.worm_mut(WormId(2)) {
        w.pos = Vec2::new(180.0, 380.0);
    }

    let bazooka = WeaponDef::bazooka();
    world.fire_weapon(WormId(1), &bazooka);
    assert_eq!(world.projectiles.len(), 1);

    // Simulate some ticks
    for _ in 0..300 {
        world.step(&[]);
        if world.projectiles.is_empty() {
            break;
        }
    }

    // Projectile should have exploded (hit terrain/worm/out)
    assert!(world.projectiles.is_empty());
    let target = world.worm(WormId(2)).unwrap();
    assert!(target.health < 100, "target should take damage, hp={}", target.health);
}

#[test]
fn terrain_carve_creates_hole() {
    let mut world = World::new(WorldConfig::default());
    let center = Vec2::new(200.0, world.config.height as f32 * 2.0 / 3.0 + 10.0);
    assert!(world.terrain.is_solid(center.x as i32, center.y as i32));
    world.terrain.carve_circle(center, 30.0);
    assert!(!world.terrain.is_solid(center.x as i32, center.y as i32));
}
