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

