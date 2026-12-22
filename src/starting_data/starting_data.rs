use glam::Vec2;
use crate::compute::body::Body;
use crate::consts::{BLACK_HOLE_MASS, CLUSTER_RADIUS_MIN, CLUSTER_RADIUS_MAX, NEW_STAR, NEW_STAR_MASS, TOTAL_STAR_MASS, ABS_POSITION, STAR_COUNT};
use crate::starting_data::floating_cluster::floating_cluster;
use crate::starting_data::solar_system::solar_system_data;

pub fn starting_data(star_count:usize) -> Vec<Body>{
    let mut num_stars = if NEW_STAR {star_count - 2} else {star_count - 1};
    num_stars -= 1;

    let _1 = solar_system_data();
    let mut _2 = floating_cluster(num_stars/2, TOTAL_STAR_MASS, CLUSTER_RADIUS_MIN, CLUSTER_RADIUS_MAX, BLACK_HOLE_MASS, NEW_STAR_MASS, Vec2::ZERO);
    let _3 = [_2.clone(),floating_cluster(num_stars/2,TOTAL_STAR_MASS,CLUSTER_RADIUS_MIN,CLUSTER_RADIUS_MAX,BLACK_HOLE_MASS, NEW_STAR_MASS, ABS_POSITION)].concat();
    println!("{}, {}", STAR_COUNT, _3.len());
    _2
}