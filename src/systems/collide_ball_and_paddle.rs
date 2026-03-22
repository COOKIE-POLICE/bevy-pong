use crate::components::*;
use bevy::prelude::*;

pub fn collide_ball_and_paddle(
    paddle_query: Query<(&Transform, &Paddle, Has<PlayerPaddle>)>,
    mut ball_query: Query<(&mut Velocity, &Transform, &Ball)>,
    mut score: ResMut<Score>,
    mut score_text_query: Query<&mut Text, With<ScoreText>>,
    game_state: Res<GameState>,
) {
    if game_state.is_over {
        return;
    }

    for (paddle_transform, paddle, is_player_paddle) in paddle_query {
        for (mut ball_velocity, ball_transform, ball) in &mut ball_query {
            let bottom_of_ball = ball_transform.translation.y - ball.radius;
            let top_of_ball = ball_transform.translation.y + ball.radius;
            let top_of_paddle = paddle_transform.translation.y + paddle.height / 2.0;
            let bottom_of_paddle = paddle_transform.translation.y - paddle.height / 2.0;
            if bottom_of_ball < top_of_paddle
                && ball_transform.translation.x
                    > paddle_transform.translation.x - paddle.width / 2.0
                && ball_transform.translation.x
                    < paddle_transform.translation.x + paddle.width / 2.0
                && top_of_ball > bottom_of_paddle
                && ((ball_velocity.y < 0.0
                    && ball_transform.translation.y > paddle_transform.translation.y)
                    || (ball_velocity.y > 0.0
                        && ball_transform.translation.y < paddle_transform.translation.y))
            {
                let speed = (ball_velocity.x.powi(2) + ball_velocity.y.powi(2)).sqrt();
                let jitter = (fastrand::f32() * 2.0 - 1.0) * 1.8;
                ball_velocity.x += jitter;

                let x_max = speed * 0.9;
                ball_velocity.x = ball_velocity.x.clamp(-x_max, x_max);
                let new_y = (speed.powi(2) - ball_velocity.x.powi(2)).sqrt();
                ball_velocity.y = if ball_velocity.y < 0.0 { new_y } else { -new_y };

                if is_player_paddle {
                    score.0 += 1;
                    for mut text in &mut score_text_query {
                        text.0 = format!("Score: {}", score.0);
                    }
                }
            }
        }
    }
}
