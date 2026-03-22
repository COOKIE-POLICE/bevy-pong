use crate::components::*;
use bevy::prelude::*;

pub fn game_over_and_retry(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    mut game_state: ResMut<GameState>,
    mut score: ResMut<Score>,
    mut teleport_ability: ResMut<TeleportAbility>,
    mut ball_query: Query<
        (&mut Transform, &mut Velocity, &Ball),
        (Without<PlayerPaddle>, Without<EnemyPaddle>),
    >,
    mut player_paddle_query: Query<
        (&mut Transform, &mut Velocity),
        (With<PlayerPaddle>, Without<EnemyPaddle>, Without<Ball>),
    >,
    mut enemy_paddle_query: Query<
        (&mut Transform, &mut Velocity),
        (With<EnemyPaddle>, Without<PlayerPaddle>, Without<Ball>),
    >,
    mut game_over_text_query: Query<&mut Visibility, With<GameOverText>>,
    mut score_text_query: Query<&mut Text, With<ScoreText>>,
) {
    let bottom_edge = -(window.height() / 2.0);

    if !game_state.is_over {
        for (ball_transform, mut ball_velocity, ball) in &mut ball_query {
            if ball_transform.translation.y <= bottom_edge + ball.radius {
                game_state.is_over = true;
                ball_velocity.x = 0.0;
                ball_velocity.y = 0.0;
                for mut visibility in &mut game_over_text_query {
                    *visibility = Visibility::Visible;
                }
                break;
            }
        }
    }

    if game_state.is_over && keyboard_input.just_pressed(KeyCode::KeyR) {
        game_state.is_over = false;
        score.0 = 0;
        teleport_ability.time_left = 0.0;

        for mut text in &mut score_text_query {
            text.0 = "Score: 0".to_string();
        }

        for mut visibility in &mut game_over_text_query {
            *visibility = Visibility::Hidden;
        }

        for (mut ball_transform, mut ball_velocity, _) in &mut ball_query {
            let base_speed = 14.0;
            let random_x = fastrand::f32() * 2.0 - 1.0;
            let x = random_x * (base_speed * 0.7);
            let y = (base_speed.powi(2) - x.powi(2)).sqrt();

            ball_transform.translation.x = 0.0;
            ball_transform.translation.y = 0.0;
            ball_velocity.x = x;
            ball_velocity.y = y;
        }

        for (mut transform, mut velocity) in &mut player_paddle_query {
            transform.translation.x = 0.0;
            transform.translation.y = -(window.height() / 2.0) + 30.0;
            velocity.x = 0.0;
            velocity.y = 0.0;
        }

        for (mut transform, mut velocity) in &mut enemy_paddle_query {
            transform.translation.x = 0.0;
            transform.translation.y = (window.height() / 2.0) - 30.0;
            velocity.x = 0.0;
            velocity.y = 0.0;
        }
    }
}
