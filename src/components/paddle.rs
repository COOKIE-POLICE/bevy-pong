use bevy::prelude::*;

#[derive(Component)]
pub struct Paddle {
    pub width: f32,
    pub height: f32,
}

impl Paddle {
    pub fn new(width: f32, height: f32) -> Self {
        return Self { width, height };
    }
}
