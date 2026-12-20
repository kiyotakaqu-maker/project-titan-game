use bevy::prelude::*;

#[derive(Component)]
struct Hero { facing: Vec3 }
#[derive(Component)]
struct EnemyMinion;
#[derive(Component)]
struct Bolt { velocity: Vec3, ttl: Timer }
#[derive(Resource, Default)]
struct Economy { gold: u32, experience: u32 }

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "PROJECT TITAN | WASD move • SPACE/Q attack • E dash • R burst".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<Economy>()
        .add_systems(Startup, setup_arena)
        .add_systems(Update, (move_hero, cast_abilities, move_bolts, move_minions, resolve_hits).chain())
        .run();
}

fn mat(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: color, perceptual_roughness: 0.82, ..default() })
}

fn setup_arena(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 36.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight { illuminance: 13000.0, shadows_enabled: true, ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.55, 0.0)),
    ));

    let grass = mat(&mut materials, Color::srgb(0.12, 0.25, 0.17));
    let lane  = mat(&mut materials, Color::srgb(0.42, 0.38, 0.29));
    let river = mat(&mut materials, Color::srgb(0.06, 0.24, 0.38));
    let blue  = mat(&mut materials, Color::srgb(0.12, 0.48, 0.95));
    let red   = mat(&mut materials, Color::srgb(0.85, 0.18, 0.16));
    let gold  = mat(&mut materials, Color::srgb(1.0, 0.68, 0.12));
    let stone = mat(&mut materials, Color::srgb(0.38, 0.40, 0.44));
    let tree  = mat(&mut materials, Color::srgb(0.08, 0.34, 0.18));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(76.0, 76.0))),
        MeshMaterial3d(grass),
    ));
    for x in [-13.0, 0.0, 13.0] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(4.0, 0.12, 68.0))),
            MeshMaterial3d(lane.clone()),
            Transform::from_xyz(x, 0.08, 0.0),
        ));
    }
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(76.0, 0.08, 4.0))),
        MeshMaterial3d(river),
        Transform::from_xyz(0.0, 0.06, 0.0),
    ));

    for (z, team) in [(-31.0, red.clone()), (31.0, blue.clone())] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(20.0, 2.2, 8.0))),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(0.0, 1.1, z),
        ));
        for x in [-13.0, 0.0, 13.0] {
            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.35, 5.0))),
                MeshMaterial3d(team.clone()),
                Transform::from_xyz(x, 2.5, z.signum() * 20.0),
            ));
        }
    }
    for x in [-13.0, 0.0, 13.0] {
        for z in [-17.0, 17.0] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.6, 5.0, 2.6))),
                MeshMaterial3d(if z < 0.0 { red.clone() } else { blue.clone() }),
                Transform::from_xyz(x, 2.5, z),
            ));
        }
    }
    for (x, z) in [(-24.0,-20.0),(-22.0,-16.0),(-25.0,17.0),(-21.0,21.0),(23.0,-19.0),(25.0,-15.0),(22.0,17.0),(25.0,22.0)] {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.9, 3.8))),
            MeshMaterial3d(tree.clone()),
            Transform::from_xyz(x, 1.9, z),
        ));
    }
    commands.spawn((
        Mesh3d(meshes.add(Capsule3d::default())),
        MeshMaterial3d(gold),
        Transform::from_xyz(0.0, 1.1, 10.0),
        Hero { facing: Vec3::new(0.0, 0.0, -1.0) },
    ));

    for i in 0..6 {
        let x = [-13.0, 0.0, 13.0][i % 3] + (i as f32 % 2.0) * 1.3;
        let z = -23.0 + (i as f32 / 3.0).floor() * 2.0;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 1.35, 1.0))),
            MeshMaterial3d(red.clone()),
            Transform::from_xyz(x, 0.75, z),
            EnemyMinion,
        ));
    }
}

fn move_hero(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut q: Query<(&mut Transform, &mut Hero)>) {
    let Ok((mut t, mut h)) = q.get_single_mut() else { return; };
    let mut d = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { d.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) { d.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) { d.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) { d.x += 1.0; }
    if d.length_squared() > 0.0 {
        d = d.normalize();
        h.facing = d;
        t.translation += d * 9.0 * time.delta_secs();
        t.translation.x = t.translation.x.clamp(-33.0, 33.0);
        t.translation.z = t.translation.z.clamp(-33.0, 33.0);
    }
}

fn cast_abilities(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut q: Query<(&mut Transform, &Hero)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut t, h)) = q.get_single_mut() else { return; };
    if keys.just_pressed(KeyCode::KeyE) { t.translation += h.facing * 6.0; }
    let attack = keys.just_pressed(KeyCode::Space);
    let skill = keys.just_pressed(KeyCode::KeyQ);
    if attack || skill {
        let color = if skill { Color::srgb(0.25, 0.9, 1.0) } else { Color::srgb(1.0, 0.78, 0.25) };
        let projectile_mat = mat(&mut materials, color);
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(if skill { 0.55 } else { 0.32 }))),
            MeshMaterial3d(projectile_mat),
            Transform::from_translation(t.translation + h.facing * 1.4 + Vec3::Y * 0.25),
            Bolt {
                velocity: h.facing * if skill { 22.0 } else { 16.0 },
                ttl: Timer::from_seconds(1.8, TimerMode::Once),
            },
        ));
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let burst = mat(&mut materials, Color::srgb(0.95, 0.2, 0.9));
        for i in 0..12 {
            let a = std::f32::consts::TAU * i as f32 / 12.0;
            let d = Vec3::new(a.cos(), 0.0, a.sin());
            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(0.42))),
                MeshMaterial3d(burst.clone()),
                Transform::from_translation(t.translation + Vec3::Y * 0.2),
                Bolt { velocity: d * 17.0, ttl: Timer::from_seconds(1.4, TimerMode::Once) },
            ));
        }
    }
}

fn move_bolts(mut commands: Commands, time: Res<Time>, mut q: Query<(Entity, &mut Transform, &mut Bolt)>) {
    for (e, mut t, mut b) in &mut q {
        t.translation += b.velocity * time.delta_secs();
        b.ttl.tick(time.delta());
        if b.ttl.finished() {
            commands.entity(e).despawn();
        }
    }
}

fn move_minions(
    time: Res<Time>,
    heroes: Query<&Transform, With<Hero>>,
    mut minions: Query<&mut Transform, With<EnemyMinion>>,
) {
    let Ok(hero) = heroes.get_single() else { return; };
    for mut m in &mut minions {
        let d = (hero.translation - m.translation).normalize_or_zero();
        m.translation += d * 1.8 * time.delta_secs();
    }
}

fn resolve_hits(
    mut commands: Commands,
    mut economy: ResMut<Economy>,
    bolts: Query<(Entity, &Transform), With<Bolt>>,
    minions: Query<(Entity, &Transform), With<EnemyMinion>>,
) {
    for (be, bt) in &bolts {
        for (me, mt) in &minions {
            if bt.translation.distance(mt.translation) < 1.2 {
                commands.entity(be).despawn();
                commands.entity(me).despawn();
                economy.gold += 25;
                economy.experience += 35;
                info!("Minion defeated! Gold: {}, XP: {}", economy.gold, economy.experience);
                break;
            }
        }
    }
}
