
use glam::{Vec2, Vec4};
use crate::consts::*;
use crate::compute::body::Body;

const G: f32 = 1.0;

// Circular orbital velocity around the Sun.
fn orbital_velocity(distance: f32) -> f32 {
    (G * M_SUN / distance).sqrt()
}



pub fn solar_system_data() -> Vec<Body> {
    vec![
    // Sun
    Body {
        position: Vec2 { x: 0.0, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: 0.0 },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN,
        radius: RADIUS,
        color: Vec4::new(1.0,0.55,0.0,1.0),
    },

    // Mercury
    Body {
        position: Vec2 { x: AU * 0.39, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 0.39) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.000000166,
        radius: RADIUS,
        color: Vec4::new(0.5,0.5,0.5,1.0),
    },

    // Venus
    Body {
        position: Vec2 { x: AU * 0.72, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 0.72) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.000002450,
        radius: RADIUS,
        color: Vec4::new(1.0,0.75,0.2,1.0),
    },

    // Earth
    Body {
        position: Vec2 { x: AU, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.000003000,
        radius: RADIUS,
        color: Vec4::new(
            0.1, 0.3, 1.0, 1.0
        ),
    },

    // Mars
    Body {
        position: Vec2 { x: AU * 1.52, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 1.52) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.000000323,
        radius: RADIUS,
        color: Vec4::new(
            1.0,0.1,0.05, 1.0
        ),
    },

    // Jupiter
    Body {
        position: Vec2 { x: AU * 5.2, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 5.2) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.0009550,
        radius: RADIUS,
        color: Vec4::new(
            0.8,0.65, 0.4, 1.0
        ),
    },

    // Saturn
    Body {
        position: Vec2 { x: AU * 9.58, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 9.58) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.0002860,
        radius: RADIUS,
        color: Vec4::new(
            1.0,0.85, 0.3, 1.0
        ),
    },

    // Uranus
    Body {
        position: Vec2 { x: AU * 19.2, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 19.2) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.0000437,
        radius: RADIUS,
        color: Vec4::new(
            0.3,0.8,0.9,1.0
        ),
    },

    // Neptune
    Body {
        position: Vec2 { x: AU * 30.1, y: 0.0 },
        velocity: Vec2 { x: 0.0, y: orbital_velocity(AU * 30.1) },
        acceleration: Vec2 { x: 0.0, y: 0.0 },
        mass: M_SUN * 0.0000515,
        radius: RADIUS,
        color: Vec4::new(
            0.1,0.2,0.8,1.0
        ),
    },
    ]}
