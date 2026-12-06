use bevy::prelude::*;
use game_content::default_weapons;
use game_core::{InputFrame, TeamId, WeaponDef, World, WorldConfig, Worm, WormId};

#[derive(Resource)]
struct Game {
    world: World,
    weapons: Vec<WeaponDef>,
    active_weapon: usize,
    active_worm: WormId,
}

#[derive(Component)]
struct WormSprite(WormId);
#[derive(Component)]
struct ProjectileSprite;
#[derive(Component)]
struct TerrainSprite;

pub fn run() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Annelids 2: Future".into(),
            resolution: (1280.0, 720.0).into(),
            ..default()
        }),
        ..default()
    }))
    .insert_resource(ClearColor(Color::srgb(0.25, 0.55, 0.95)))
    .add_systems(Startup, setup)
    .add_systems(Update, (handle_input, sync_sprites).chain());

    app.run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let mut world = World::new(WorldConfig {
        width: 1280,
        height: 720,
        ..WorldConfig::default()
    });
    world.terrain = game_core::Terrain::new_flat(1280, 720, 460);
    world.terrain.carve_circle(Vec2::new(640.0, 500.0), 90.0);

    let w1 = Worm::new(WormId(1), TeamId(0), "P1", Vec2::new(300.0, 420.0));
    let w2 = Worm::new(WormId(2), TeamId(1), "P2", Vec2::new(900.0, 420.0));
    let id1 = w1.id;
    world.add_worm(w1);
    world.add_worm(w2);

    commands.spawn((
        Sprite {
            color: Color::srgb(0.35, 0.22, 0.10),
            custom_size: Some(Vec2::new(1280.0, 260.0)),
            ..default()
        },
        Transform::from_xyz(0.0, -230.0, 0.0),
        TerrainSprite,
    ));

    for worm in &world.worms {
        let color = if worm.team.0 == 0 {
            Color::srgb(0.9, 0.3, 0.3)
        } else {
            Color::srgb(0.3, 0.4, 1.0)
        };
        commands.spawn((
            Mesh2d(meshes.add(Circle::new(worm.radius))),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(worm.pos.x - 640.0, 360.0 - worm.pos.y, 1.0),
            WormSprite(worm.id),
        ));
    }

    commands.insert_resource(Game {
        world,
        weapons: default_weapons(),
        active_weapon: 0,
        active_worm: id1,
    });
}

fn handle_input(keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<Game>) {
    let mut input = InputFrame::default();
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        input.move_x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        input.move_x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        input.aim_delta_deg += 1.5;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        input.aim_delta_deg -= 1.5;
    }
    if keys.just_pressed(KeyCode::Space) {
        input.jump = true;
    }

    let fire = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::KeyF);
    let worm_id = game.active_worm;
    if fire {
        let def = game.weapons[game.active_weapon].clone();
        game.world.fire_weapon(worm_id, &def);
    }

    game.world.step(&[(worm_id, input)]);

    if keys.just_pressed(KeyCode::Tab) {
        let ids: Vec<WormId> = game
            .world
            .worms
            .iter()
            .filter(|w| w.is_alive())
            .map(|w| w.id)
            .collect();
        if let Some(pos) = ids.iter().position(|id| *id == game.active_worm) {
            if !ids.is_empty() {
                game.active_worm = ids[(pos + 1) % ids.len()];
            }
        }
    }
}

fn sync_sprites(
    mut commands: Commands,
    game: Res<Game>,
    mut worm_q: Query<(&WormSprite, &mut Transform, &mut Visibility)>,
    proj_q: Query<Entity, With<ProjectileSprite>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (ws, mut t, mut vis) in &mut worm_q {
        if let Some(w) = game.world.worm(ws.0) {
            t.translation.x = w.pos.x - 640.0;
            t.translation.y = 360.0 - w.pos.y;
            *vis = if w.is_alive() {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }

    for e in &proj_q {
        commands.entity(e).despawn();
    }
    for p in &game.world.projectiles {
        commands.spawn((
            Mesh2d(meshes.add(Circle::new(p.radius))),
            MeshMaterial2d(materials.add(Color::srgb(1.0, 1.0, 0.2))),
            Transform::from_xyz(p.pos.x - 640.0, 360.0 - p.pos.y, 2.0),
            ProjectileSprite,
        ));
    }
}

// Android entrypoint (best-effort). On Android, Bevy expects a GameActivity entrypoint.
#[cfg(target_os = "android")]
#[bevy_main]
pub fn android_main() {
    run();
}
