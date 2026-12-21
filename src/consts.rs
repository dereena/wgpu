pub const GRAVITY:f32 = 1.0;
pub const AU:f32 = 1.0; // Pixels in a standard distance unit
pub const M_SUN:f32 = 1.0; // Mass of the standard distance unit
pub const RADIUS:f32 = 0.02;
pub const EPSILON:f32 = 1.0;

pub const STAR_COUNT:u32 = 10000;
pub const TOTAL_STAR_MASS:f32 = 120.0 * M_SUN;
pub const CLUSTER_RADIUS:f32 = 4.0 * AU;
pub const BLACK_HOLE_MASS:f32 = 300.0 * M_SUN;

pub const NEW_STAR_MASS:f32 = 800.0 * M_SUN; //ignore for now


pub const WORKGROUP_SIZE:u32 = 64;
pub const FIXED_DT:f32 = 1.0/60.0;
pub const ACCUMULATOR_MAX:f32 = FIXED_DT.abs() * 1.0;
pub const SUBSTEPS:u32 = 1;


pub const FULLSCREEN:bool = true;
pub const STARTING_ZOOM:f32 = 0.1; // Starting zoom; as au gets smaller (and radius), zoom in more
pub const ZOOM_LOWER_BOUND:f32 = STARTING_ZOOM*1.0/100.0;
pub const ZOOM_UPPER_BOUND:f32 = STARTING_ZOOM*40.0;
pub const ZOOM_MULT:f32 = 0.03;


