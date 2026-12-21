use crate::compute::body::Body;
use crate::consts::{BLACK_HOLE_MASS, CLUSTER_RADIUS, NEW_STAR_MASS, STAR_COUNT, TOTAL_STAR_MASS};
use crate::starting_data::floating_cluster::floating_cluster;
use crate::starting_data::solar_system::solar_system_data;

pub fn starting_data() -> Vec<Body>{
    let _1 = solar_system_data();
    let _2 = floating_cluster(STAR_COUNT as usize - 1,TOTAL_STAR_MASS,CLUSTER_RADIUS,BLACK_HOLE_MASS, NEW_STAR_MASS);
    //let _3 = generate_cluster_2(star_count,total_star_mass,radius,black_hole_mass);
    _2
}