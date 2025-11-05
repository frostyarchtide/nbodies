use crate::body::*;
use bevy::prelude::*;

#[derive(Component, Default)]
#[require(Camera3d)]
pub struct Player;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, follow_center);
    }
}

fn follow_center(
    mut camera: Single<&mut Transform, With<Player>>,
    bodies: Query<(&GlobalTransform, &Mass), With<Body>>,
) {
    let mut total_mass = 0.;
    let mut center = Vec3::ZERO;
    for (transform, mass) in bodies.iter() {
        center += transform.translation() * mass.0;
        total_mass += mass.0;
    }

    center /= total_mass;
    camera.translation = center + Vec3::new(0., 0., 25.);
}
