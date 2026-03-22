use crate::components::*;
use bevy::prelude::*;

pub fn teleport_player_to_ball(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    window: Single<&Window>,
    game_state: Res<GameState>,
    ball_query: Single<&Transform, (With<Ball>, Without<PlayerPaddle>)>,
    mut ability: ResMut<TeleportAbility>,
    mut player_query: Query<(&mut Transform, &Paddle, &mut Velocity), With<PlayerPaddle>>,
    mut cooldown_text_query: Query<(&mut Text, &mut TextColor), With<TeleportCooldownText>>,
) {
    if !game_state.is_over && ability.time_left > 0.0 {
        ability.time_left = (ability.time_left - time.delta_secs()).max(0.0);
    }

    if !game_state.is_over
        && ability.time_left <= 0.0
        && keyboard_input.just_pressed(KeyCode::Space)
    {
        let ball_x = ball_query.translation.x;
        let left_edge = -(window.width() / 2.0);
        let right_edge = window.width() / 2.0;

        for (mut transform, paddle, mut velocity) in &mut player_query {
            let half_width = paddle.width / 2.0;
            let min_x = left_edge + half_width;
            let max_x = right_edge - half_width;
            transform.translation.x = ball_x.clamp(min_x, max_x);
            velocity.x = 0.0;
        }

        ability.time_left = ability.cooldown_secs;
    }

    let (status, color) = if game_state.is_over {
        ("Disabled".to_string(), Color::srgb(0.6, 0.6, 0.6))
    } else if ability.time_left <= 0.0 {
        ("Ready".to_string(), Color::srgb(0.0, 1.0, 0.0))
    } else {
        (
            format!("{:.1}s", ability.time_left),
            Color::srgb(1.0, 0.9, 0.0),
        )
    };

    for (mut text, mut text_color) in &mut cooldown_text_query {
        text.0 = format!("Teleport [Space]: {}", status);
        text_color.0 = color;
    }
}
