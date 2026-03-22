use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct GameState {
    pub is_over: bool,
}

#[derive(Resource)]
pub struct TeleportAbility {
    pub cooldown_secs: f32,
    pub time_left: f32,
}

impl Default for TeleportAbility {
    fn default() -> Self {
        Self {
            cooldown_secs: 7.0,
            time_left: 0.0,
        }
    }
}

#[derive(Component)]
pub struct PlayerPaddle;

#[derive(Component)]
pub struct EnemyPaddle;

#[derive(Component)]
pub struct GameOverText;

#[derive(Component)]
pub struct TeleportCooldownText;
