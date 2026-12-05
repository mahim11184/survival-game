use bevy::prelude::*;

pub struct PlayerPlugin;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct FollowCamera;

#[derive(Resource)]
struct CameraRig {
    yaw: f32,
    pitch: f32,
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CameraRig {
            yaw: 0.0,
            pitch: -0.22,
        })
        .add_systems(Startup, spawn_player)
        .add_systems(Update, (move_player, orbit_camera).chain());
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        PbrBundle {
            mesh: meshes.add(Capsule3d::new(0.38, 1.0)),
            material: materials.add(Color::srgb(0.16, 0.34, 0.28)),
            transform: Transform::from_xyz(0.0, 1.05, 0.0),
            ..default()
        },
        Player,
    ));

    commands.spawn((
        Camera3dBundle {
            transform: Transform::from_xyz(0.0, 3.5, 7.5)
                .looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
            ..default()
        },
        FollowCamera,
    ));
}

fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut player: Query<&mut Transform, With<Player>>,
    camera: Query<&Transform, (With<FollowCamera>, Without<Player>)>,
) {
    let Ok(mut transform) = player.get_single_mut() else { return; };
    let Ok(camera_transform) = camera.get_single() else { return; };

    let mut input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { input.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { input.y -= 1.0; }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { input.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { input.x += 1.0; }

    if input.length_squared() > 0.0 {
        input = input.normalize();
        let forward = Vec3::new(camera_transform.forward().x, 0.0, camera_transform.forward().z).normalize_or_zero();
        let right = Vec3::new(camera_transform.right().x, 0.0, camera_transform.right().z).normalize_or_zero();
        let direction = (right * input.x - forward * input.y).normalize_or_zero();
        transform.translation += direction * 4.0 * time.delta_seconds();
        transform.translation.y = 1.05;
        transform.rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
    }
}

fn orbit_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut rig: ResMut<CameraRig>,
    player: Query<&Transform, (With<Player>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<Player>)>,
) {
    let Ok(target) = player.get_single() else { return; };
    let Ok(mut camera) = camera.get_single_mut() else { return; };

    let mut orbit = 0.0;
    if keys.pressed(KeyCode::KeyQ) { orbit += 1.0; }
    if keys.pressed(KeyCode::KeyE) { orbit -= 1.0; }
    rig.yaw += orbit * time.delta_seconds() * 1.8;

    let distance = 7.5;
    let offset = Vec3::new(rig.yaw.sin() * distance, 3.0, rig.yaw.cos() * distance);
    camera.translation = target.translation + offset;
    camera.look_at(target.translation + Vec3::Y * 0.6, Vec3::Y);
}
