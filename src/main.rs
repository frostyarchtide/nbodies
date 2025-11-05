mod body;
mod player;

use crate::{body::*, player::*};
use bevy::prelude::*;
#[allow(unused_imports)]
#[cfg(debug_assertions)]
use bevy_dylib;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: String::from("N-Bodies"),
                    resizable: false,
                    ..default()
                }),
                ..default()
            }),
            BodyPlugin,
            PlayerPlugin,
        ))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(-1., 1., 1.).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Player,
        Camera3d::default(),
        Transform::from_xyz(0., 0., 15.).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Body::default(),
        Mesh3d(meshes.add(Sphere::new(1.))),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        Transform::from_xyz(0., 0., 0.),
        Velocity(Vec3::new(0., 0., 0.)),
        Mass(4.),
    ));

    commands.spawn((
        Body::default(),
        Mesh3d(meshes.add(Sphere::default())),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        Transform::from_xyz(0., 10., 0.),
        Velocity(Vec3::new(-15., 0., 0.)),
    ));
}
