use crate::components::*;
use bevy::prelude::*;

pub fn spawn_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let radius = 10.0;
    let base_speed = 14.0;
    let random_x = fastrand::f32() * 2.0 - 1.0;
    let x = random_x * (base_speed * 0.7);
    let y = (base_speed.powi(2) - x.powi(2)).sqrt();

    commands.spawn((
        Mesh2d(meshes.add(Circle::new(radius))),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::from(LinearRgba::RED)))),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Velocity::new(x, y),
        Ball::new(radius),
    ));
}
