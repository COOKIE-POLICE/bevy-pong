use crate::components::*;
use bevy::prelude::*;

pub fn spawn_paddle(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let width = 100.0;
    let height = 20.0;

    commands.spawn((
        PlayerPaddle,
        Paddle::new(width, height),
        Velocity::new(0.0, 0.0),
        Transform::from_xyz(0.0, -(window.height() / 2.0) + height * 1.5, 0.0),
        Mesh2d(meshes.add(Rectangle::new(width, height))),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::from(LinearRgba::RED)))),
    ));

    commands.spawn((
        EnemyPaddle,
        Paddle::new(width, height),
        Velocity::new(0.0, 0.0),
        Transform::from_xyz(0.0, (window.height() / 2.0) - height * 1.5, 0.0),
        Mesh2d(meshes.add(Rectangle::new(width, height))),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::from(LinearRgba::BLUE)))),
    ));
}
