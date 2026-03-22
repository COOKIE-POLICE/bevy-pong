use crate::components::*;
use bevy::prelude::*;

pub fn move_paddle(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    mut paddle_query: Query<(&mut Transform, &Paddle, &mut Velocity), With<PlayerPaddle>>,
    time: Res<Time>,
    game_state: Res<GameState>,
) {
    if game_state.is_over {
        for (_, _, mut velocity) in &mut paddle_query {
            velocity.x = 0.0;
        }
        return;
    }

    let mut direction = 0.0;
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction = -1.0;
    } else if keyboard_input.pressed(KeyCode::KeyD) {
        direction = 1.0;
    }

    let left_edge = -(window.width() / 2.0);
    let right_edge = window.width() / 2.0;

    for (mut transform, paddle, mut velocity) in &mut paddle_query {
        let speed = 500.0;
        let displacement = direction * speed * time.delta_secs();
        transform.translation.x += displacement;

        let half_width = paddle.width / 2.0;
        let min_x = left_edge + half_width;
        let max_x = right_edge - half_width;
        transform.translation.x = transform.translation.x.clamp(min_x, max_x);

        velocity.x = 0.0;
    }
}
