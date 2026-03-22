use crate::components::*;
use bevy::prelude::*;

pub fn move_and_slide(mut query: Query<(&Velocity, &mut Transform)>, game_state: Res<GameState>) {
    if game_state.is_over {
        return;
    }
    for (velocity, mut transform) in &mut query {
        transform.translation.x += velocity.x;
        transform.translation.y += velocity.y;
    }
}
