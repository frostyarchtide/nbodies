use crate::player::*;
use bevy::prelude::*;
use std::collections::VecDeque;

const G: f32 = 1.0e+3;

#[derive(Component)]
pub struct Mass(pub f32);

impl Default for Mass {
    fn default() -> Self {
        Self(1.)
    }
}

#[derive(Component, Default)]
pub struct Acceleration(pub Vec3);

#[derive(Component, Default)]
pub struct Velocity(pub Vec3);

#[derive(Component, Default)]
#[require(Transform, Velocity, Acceleration, Mass)]
pub struct Body {
    pub history: VecDeque<Vec3>,
}

pub struct BodyPlugin;

impl Plugin for BodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (leapfrog_begin, apply_gravity, leapfrog_end).chain(),
        )
        .add_systems(Update, draw_history);
    }
}

fn leapfrog_begin(
    time: Res<Time>,
    mut bodies: Query<(&mut Transform, &mut Velocity, &Acceleration), With<Body>>,
) {
    for (mut transform, mut velocity, acceleration) in bodies.iter_mut() {
        velocity.0 += 0.5 * acceleration.0 * time.delta_secs();
        transform.translation += velocity.0 * time.delta_secs();
    }
}

fn apply_gravity(
    transform_helper: TransformHelper,
    camera: Single<&GlobalTransform, With<Camera>>,
    mut bodies: Query<(Entity, &mut Body, &mut Acceleration, &Mass), With<Body>>,
) {
    for (_, _, mut acceleration, _) in bodies.iter_mut() {
        acceleration.0 = Vec3::ZERO;
    }

    let mut bodies = bodies.iter_combinations_mut();
    while let Some(
        [
            (entity, mut body, mut acceleration, mass),
            (other_entity, mut other_body, mut other_acceleration, other_mass),
        ],
    ) = bodies.fetch_next()
    {
        let Ok(transform) = transform_helper.compute_global_transform(entity) else {
            return;
        };

        body.history
            .push_front(transform.translation() - camera.translation());
        if body.history.len() > 120 {
            body.history.pop_back();
        } else if body.history.len() <= 1 {
            body.history = vec![body.history[0]; 120].into();
        }

        let Ok(other_transform) = transform_helper.compute_global_transform(other_entity) else {
            return;
        };

        other_body
            .history
            .push_front(other_transform.translation() - camera.translation());
        if other_body.history.len() > 120 {
            other_body.history.pop_back();
        } else if other_body.history.len() <= 1 {
            other_body.history = vec![other_body.history[0]; 120].into();
        }

        let distance_squared = transform
            .translation()
            .distance_squared(other_transform.translation());
        if distance_squared > 0. {
            let direction = (other_transform.translation() - transform.translation()).normalize();
            let force = direction * G / distance_squared;
            acceleration.0 += force * other_mass.0;
            other_acceleration.0 -= force * mass.0;
        }
    }
}

fn leapfrog_end(time: Res<Time>, mut bodies: Query<(&mut Velocity, &Acceleration), With<Body>>) {
    for (mut velocity, acceleration) in bodies.iter_mut() {
        velocity.0 += 0.5 * acceleration.0 * time.delta_secs();
    }
}

fn draw_history(mut gizmos: Gizmos, camera: Single<&GlobalTransform, With<Player>>, bodies: Query<&Body>) {
    for body in bodies.iter() {
        for i in 1..body.history.len() {
            gizmos.line(
                camera.translation() + body.history[i - 1],
                camera.translation() + body.history[i],
                Color::WHITE.with_alpha(1. - i as f32 / body.history.len() as f32),
            );
        }
    }
}
