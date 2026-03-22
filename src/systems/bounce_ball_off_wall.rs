use crate::components::*;
use bevy::prelude::*;

pub fn bounce_ball_off_wall(
    mut ball_query: Query<(&mut Velocity, &Transform, &Ball)>,
    window: Single<&Window>,
    game_state: Res<GameState>,
) {
    if game_state.is_over {
        return;
    }

    let window_width = window.width();
    let window_height = window.height();
    let top_edge = window_height / 2.0;
    let left_edge = -(window_width / 2.0);
    let right_edge = window_width / 2.0;

    for (mut velocity, transform, ball) in &mut ball_query {
        if transform.translation.x >= right_edge - ball.radius
            || transform.translation.x <= left_edge + ball.radius
        {
            velocity.x = -velocity.x;
        }

        if transform.translation.y >= top_edge - ball.radius {
            velocity.y = -velocity.y;
        }
    }
}
