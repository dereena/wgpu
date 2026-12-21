use bytemuck::{Pod, Zeroable};
use glam::{Vec2};
use crate::consts::{ZOOM_MULT, ZOOM_LOWER_BOUND, ZOOM_UPPER_BOUND, STARTING_ZOOM};

#[derive(Debug)]
pub struct Camera {
    pub target:Vec2,
    pub zoom:f32,
}

#[derive(Copy, Clone, Debug, Pod, Zeroable)]
#[repr(C)]
pub struct CameraRaw {
    pub target:[f32;2],
    pub zoom:f32,
    _padding:u32, //MAKE SURE THIS HAS PADDING
}

impl Default for CameraRaw {
    fn default() -> Self {
        CameraRaw {
            target:[0.0,0.0],
            zoom: STARTING_ZOOM,
            _padding:0
        }
    }
}

impl Camera {
    pub fn new() -> Self {
        Camera {
            target:Vec2::new(0.0,0.0),
            zoom:STARTING_ZOOM,
        }
    }




    pub fn px_to_camera(&self,pixel_position: &Vec2) -> Vec2 {
        *pixel_position * self.zoom + self.target
    }

    pub fn camera_to_px(&self, cam_position: &Vec2) -> Vec2 {
        (*cam_position - self.target) / self.zoom
    }


    pub fn zoom(&mut self, mouse_position_px: Vec2, wheel: f32, screen_size:(i32,i32)) {
        let mouse_position_world = px_to_world(&mouse_position_px, screen_size);
        let pre_zoom: Vec2 = self.camera_to_px(&mouse_position_world);
        let zoom: f32 = 2f32.powf(wheel * ZOOM_MULT);
        self.zoom *= zoom;
        self.zoom = f32::clamp(self.zoom, ZOOM_LOWER_BOUND, ZOOM_UPPER_BOUND);
        self.target = mouse_position_world-pre_zoom*self.zoom;
    }

    pub fn to_raw(&self) -> CameraRaw {
        CameraRaw {
            target: self.target.to_array(),
            zoom: self.zoom,
            _padding:0,
        }
    }
}


pub fn px_to_world(position_px:&Vec2, screen_size:(i32,i32)) -> Vec2 {
    Vec2::new(-(2.0 * position_px.x / screen_size.0 as f32 - 1.0),2.0 * position_px.y / screen_size.1 as f32 - 1.0)
}

pub fn px_world_scale(position_px:&Vec2, screen_size:(i32,i32)) -> Vec2 {
    Vec2::new(-(2.0 * position_px.x / screen_size.0 as f32),2.0 * position_px.y / screen_size.1 as f32)
}