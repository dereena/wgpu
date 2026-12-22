use glam::Vec2;

pub const GRAVITY:f32 = 1.0;
pub const AU:f32 = 1.0; // Pixels in a standard distance unit
pub const M_SUN:f32 = 1.0; // Mass of the standard distance unit
pub const RADIUS:f32 = 0.05;
pub const EPSILON:f32 = 1.2;


pub const WORKGROUP_SIZE:u32 = 64; // remember to change this in the shader files when changing this
pub const FIXED_DT:f32 = 1.0/60.0; //remember to change the fixed dt in the lerp when changing this
pub const ACCUMULATOR_MAX:f32 = FIXED_DT * 15.0;
pub const SUBSTEPS:u32 = 1;


pub const STAR_COUNT:usize = 5000; //remember to change this in init()
pub const ABS_POSITION:Vec2 = Vec2 {
    x: 10.0 * AU,
    y: 0.0 * AU,
};

pub const TOTAL_STAR_MASS:f32 = 120.0 * M_SUN;
pub const CLUSTER_RADIUS_MIN:f32 = 2.0 * AU;
pub const CLUSTER_RADIUS_MAX:f32 = 5.0 * AU;
pub const BLACK_HOLE_MASS:f32 = 600.0 * M_SUN;
pub const NEW_STAR_MASS:f32 = 400.0 * M_SUN;
pub const NEW_STAR:bool = false;


pub const FULLSCREEN:bool = true;
pub const ZOOM_MULT:f32 = 0.03;
pub const STARTING_ZOOM:f32 = 0.02; // Starting zoom; as au gets smaller (and radius), zoom in more
pub const ZOOM_LOWER_BOUND:f32 = STARTING_ZOOM*1.0/100.0;
pub const ZOOM_UPPER_BOUND:f32 = STARTING_ZOOM*400.0;
pub const TIMESCALE_LOWER_BOUND:f32 = -5.0;
pub const TIMESCALE_UPPER_BOUND:f32 = 5.0;
pub const STAR_COUNT_LOWER_BOUND:u32 = 0;
pub const STAR_COUNT_UPPER_BOUND:u32 = 20000;
pub const RADIUS_LOWER_BOUND:f32 = 0.4 * RADIUS;
pub const RADIUS_UPPER_BOUND:f32 = 4.0 * RADIUS;


