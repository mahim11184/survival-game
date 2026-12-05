use bevy::prelude::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_world, spawn_forest));
    }
}

fn spawn_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(180.0, 180.0).subdivisions(1))),
        MeshMaterial3d(materials.add(Color::srgb(0.20, 0.36, 0.18))),
        Transform::default(),
    ));

    commands.spawn(DirectionalLight {
        illuminance: 12_000.0,
        shadows_enabled: true,
        ..default()
    }).insert(Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.9, -0.6, 0.0)));
}

fn spawn_forest(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let trunk_mesh = meshes.add(Cylinder::new(0.22, 2.2));
    let leaf_mesh = meshes.add(Sphere::new(1.15).mesh().ico(2).unwrap());
    let trunk_material = materials.add(Color::srgb(0.24, 0.13, 0.07));
    let leaf_material = materials.add(Color::srgb(0.08, 0.27, 0.12));

    // Fixed deterministic placement: generated once at startup, never while moving.
    for x in -8_i32..=8 {
        for z in -8_i32..=8 {
            if (x * 7 + z * 11) % 5 == 0 || (x.abs() < 2 && z.abs() < 3) {
                continue;
            }
            let px = x as f32 * 4.2 + ((z * 13 % 3) as f32 * 0.35);
            let pz = z as f32 * 4.2 + ((x * 17 % 3) as f32 * 0.35);
            commands.spawn((
                Mesh3d(trunk_mesh.clone()),
                MeshMaterial3d(trunk_material.clone()),
                Transform::from_xyz(px, 1.1, pz),
            ));
            commands.spawn((
                Mesh3d(leaf_mesh.clone()),
                MeshMaterial3d(leaf_material.clone()),
                Transform::from_xyz(px, 2.65, pz).with_scale(Vec3::new(1.0, 1.2, 1.0)),
            ));
        }
    }

    let rock_mesh = meshes.add(Sphere::new(0.65).mesh().ico(1).unwrap());
    let rock_material = materials.add(Color::srgb(0.31, 0.34, 0.33));
    for (x, z) in [(-5.0, 3.0), (6.0, -4.0), (3.0, 8.0), (-9.0, -7.0), (10.0, 2.0)] {
        commands.spawn((
            Mesh3d(rock_mesh.clone()),
            MeshMaterial3d(rock_material.clone()),
            Transform::from_xyz(x, 0.45, z).with_scale(Vec3::new(1.4, 0.8, 1.0)),
        ));
    }
}
