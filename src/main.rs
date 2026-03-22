mod components;
mod systems;

use bevy::prelude::*;
use components::*;
use systems::*;

fn main() {
    App::new()
        .insert_resource(Score::default())
        .insert_resource(GameState::default())
        .insert_resource(TeleportAbility::default())
        .add_plugins(DefaultPlugins)
        .add_systems(
            Startup,
            (spawn_camera, spawn_ball, spawn_paddle, spawn_score_text),
        )
        .add_systems(
            Update,
            (
                move_and_slide,
                bounce_ball_off_wall,
                collide_ball_and_paddle,
                move_paddle,
                teleport_player_to_ball,
                move_enemy_paddle,
                clamp_paddles_to_window,
                game_over_and_retry,
            ),
        )
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
