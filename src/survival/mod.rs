use bevy::prelude::*;

pub struct SurvivalPlugin;

#[derive(Resource)]
pub struct SurvivalStats {
    pub health: f32,
    pub hunger: f32,
    pub thirst: f32,
}

impl Plugin for SurvivalPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SurvivalStats {
            health: 100.0,
            hunger: 100.0,
            thirst: 100.0,
        })
        .add_systems(Startup, setup_hud)
        .add_systems(Update, (drain_survival, update_hud));
    }
}

#[derive(Component)]
struct SurvivalHud;

fn setup_hud(mut commands: Commands) {
    commands.spawn((
        TextBundle::from_section(
            "HEALTH 100   HUNGER 100   THIRST 100\nWASD / arrows: move     Q / E: orbit camera",
            TextStyle {
                font_size: 20.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(18.0),
            left: Val::Px(18.0),
            ..default()
        }),
        SurvivalHud,
    ));
}

fn drain_survival(time: Res<Time>, mut stats: ResMut<SurvivalStats>) {
    stats.hunger = (stats.hunger - time.delta_seconds() * 0.025).max(0.0);
    stats.thirst = (stats.thirst - time.delta_seconds() * 0.04).max(0.0);
    if stats.hunger <= 0.0 || stats.thirst <= 0.0 {
        stats.health = (stats.health - time.delta_seconds() * 0.5).max(0.0);
    }
}

fn update_hud(stats: Res<SurvivalStats>, mut hud: Query<&mut Text, With<SurvivalHud>>) {
    if !stats.is_changed() { return; }
    let Ok(mut text) = hud.get_single_mut() else { return; };
    text.sections[0].value = format!(
        "HEALTH {:.0}   HUNGER {:.0}   THIRST {:.0}\nWASD / arrows: move     Q / E: orbit camera",
        stats.health, stats.hunger, stats.thirst
    );
}
