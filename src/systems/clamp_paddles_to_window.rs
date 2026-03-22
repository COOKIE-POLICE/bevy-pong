use crate::components::*;
use bevy::prelude::*;

pub fn clamp_paddles_to_window(
    window: Single<&Window>,
    mut paddle_query: Query<(&mut Transform, &Paddle), Or<(With<PlayerPaddle>, With<EnemyPaddle>)>>,
) {
    let left_edge = -(window.width() / 2.0);
    let right_edge = window.width() / 2.0;

    for (mut transform, paddle) in &mut paddle_query {
        let half_width = paddle.width / 2.0;
        let min_x = left_edge + half_width;
        let max_x = right_edge - half_width;
        transform.translation.x = transform.translation.x.clamp(min_x, max_x);
    }
}
