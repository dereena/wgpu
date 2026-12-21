

pub mod misc;
pub mod render;
pub mod storage;
pub mod compute;
pub mod consts;
pub mod starting_data;
pub mod interface;
pub mod state;

use glfw::{Context, fail_on_errors};
use glam::Vec2;
use wgpu::hal::SurfaceError;
use interface::input::handle_events;
use state::State;
use crate::consts::FULLSCREEN;
//use wgpu::hal::SurfaceError;

fn main() {
    pollster::block_on(run())
}

async fn run() {
    let mut glfw = glfw::init(fail_on_errors!()).unwrap(); //Creating the glfw context, where fail_on_errors is the error callback reporter thing something

    let (
        mut window, //window pointer
        events, //event handler
    ) = glfw.with_primary_monitor(|glfw,monitor| {
        #[allow(unused_comparisons)]
        if FULLSCREEN { //type:ignore
            glfw.create_window(1900, 1080, "werkzeug?", glfw::WindowMode::FullScreen(monitor.unwrap()))
        } else {
            glfw.create_window(1900, 1080, "werkzeug?", glfw::WindowMode::Windowed/*glfw::WindowMode::FullScreen(monitor.unwrap())*/)
        }
    }).unwrap();


    window.set_all_polling(true); // Sets window to accept all incoming events. Can also be set to only accept certain events, like keys or mouse.

    window.make_current(); //uhhh

    window.focus(); //guess

    window.maximize(); // you never would believe it


    let mut state = State::new(&mut window).await;


    let mut mouse_held:bool = false;
    let mut cursor_position:Vec2 = Vec2::new(0.0,0.0);

    while !state.window.should_close() { // event handler, while the window is staying open:
        glfw.poll_events(); // clear the events in the event handler cache (and do something with them?)

        handle_events(&events, &mut mouse_held, &mut cursor_position, &mut state);
        state.accumulate_dt();
        state.compute();
        match state.render() {
            Ok(_) => {},
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                state.update_surface();
                state.resize(state.size);
            },

            _ => {}
        }
        state.update();
    }
}

