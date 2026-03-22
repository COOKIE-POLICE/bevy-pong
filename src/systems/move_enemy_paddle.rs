use crate::components::*;
use bevy::prelude::*;

pub fn move_enemy_paddle(
    game_state: Res<GameState>,
    window: Single<&Window>,
    ball_query: Single<&Transform, (With<Ball>, Without<EnemyPaddle>)>,
    mut enemy_query: Query<(&mut Transform, &Paddle, &mut Velocity), With<EnemyPaddle>>,
) {
    if game_state.is_over {
        for (_, _, mut velocity) in &mut enemy_query {
            velocity.x = 0.0;
        }
        return;
    }

    let ball_x = ball_query.translation.x;
    let left_edge = -(window.width() / 2.0);
    let right_edge = window.width() / 2.0;

    for (mut transform, paddle, mut velocity) in &mut enemy_query {
        let half_width = paddle.width / 2.0;
        let min_x = left_edge + half_width;
        let max_x = right_edge - half_width;
        transform.translation.x = ball_x.clamp(min_x, max_x);
        velocity.x = 0.0;
    }
}
