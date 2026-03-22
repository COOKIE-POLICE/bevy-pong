use bevy::prelude::*;

#[derive(Component)]
pub struct Ball {
    pub radius: f32,
}

impl Ball {
    pub fn new(radius: f32) -> Self {
        return Self { radius };
    }
}
