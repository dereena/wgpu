use rand::RngExt;
use crate::consts::*;
use std::f64::consts::PI;
use glam::{Vec2, Vec4};
use crate::compute::body::Body;

pub fn floating_cluster(
    star_count: usize,
    total_star_mass: f32,
    r_min: f32,
    r_max:f32,
    black_hole_mass:f32,
    new_star_mass:f32,
    abs_position:Vec2,
) -> Vec<Body> {
    let mut body_data = Vec::new();
    let individual_star_mass = total_star_mass / star_count as f32;

    // Create black hole
    body_data.push(
        Body {
            mass: black_hole_mass,
            position: Vec2::new(0.0,0.0),
            velocity: Vec2::new(0.0,0.0) + abs_position,
            acceleration: Vec2::new(0.0,0.0),
            color: Vec4::new(0.05,0.05,0.05,1.0),
            radius: 4.0,
        },
    );
    // Generate stars
    let mut rng = rand::rng();
    for _ in 0..star_count {
        let theta = rng.random_range(0.0..2.0 * PI as f32);
        let u = rng.random_range(0.0..1.0);

        // Uniform distribution by area
        let r = (r_min.powi(2) + u * (r_max.powi(2) - r_min.powi(2))).sqrt();

        let position = Vec2::new(
            r * theta.cos(),
            r * theta.sin(),
        );

        body_data.push(
            Body {
                mass: individual_star_mass,
                position:position + abs_position,
                velocity: Vec2::new(0.0,0.0),
                acceleration: Vec2::new(0.0,0.0),
                color: Vec4::new(
                    1.0,
                    rng.random_range(0.6..1.0),
                    rng.random_range(0.2..0.7),
                    0.7,),
                radius: 1.0,
            },
        );
    }
    if NEW_STAR {
        let new_star = Body {
            mass: new_star_mass,
            position: Vec2::new(30.0 * AU, -10.0 * AU) + abs_position,
            velocity: Vec2::new(0.0, 0.0),
            acceleration: Vec2::new(0.0, 0.0),
            color: Vec4::new(1.0, 1.0, 1.0, 1.0),
            radius: 5.0,
        };


        body_data.push(new_star);
    }
    // Assign orbital velocities
    body_data
}
/*
fn init_accelerations(bodies: &mut Vec<Body>) {
    let accelerations = compute_accelerations(bodies);

    for (body, acceleration) in bodies.iter_mut().zip(accelerations) {
        body.acceleration = acceleration;
    }
}



fn compute_accelerations(bodies: &[Body]) -> Vec<Vec2> {
    let length = bodies.len();
    let mut new_accelerations = vec![Vec2::ZERO; length];

    new_accelerations.par_iter_mut().enumerate().for_each(|(i, acceleration_2)| {
        let mut acceleration = Vec2::ZERO;

        for j in 0..length {
            if i == j {
                continue;
            }

            let displacement = bodies[i].position - bodies[j].position;

            let distance_squared = displacement.length_squared();
            let epsilon_distance = distance_squared + 1.0;

            let inv_distance = epsilon_distance.sqrt().recip();
            let inv_distance_cubed = inv_distance.powi(3);

            acceleration -= 1.0
                * displacement
                * bodies[j].mass
                * inv_distance_cubed;
        }

        *acceleration_2 = acceleration;
    });

    new_accelerations
}

 */