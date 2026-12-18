pub mod structs;
pub mod render;
pub mod input;

use glfw::{fail_on_errors, Context, WindowEvent};
use structs::state::State;
use input::handle_keys;
//use wgpu::hal::SurfaceError;

fn main() {
    pollster::block_on(run())
}

async fn run() {
    let mut glfw = glfw::init(fail_on_errors!()).unwrap(); //Creating the glfw context, where fail_on_errors is the error callback reporter thing something
    let (
        mut window, //window pointer
        events, //event handler
    ) = glfw.create_window(800,600,"werkzeug?", glfw::WindowMode::Windowed).unwrap();

    window.set_all_polling(true); // Sets window to accept all incoming events. Can also be set to only accept certain events, like keys or mouse.

    window.make_current(); //uhhh

    let mut state = State::new(&mut window).await;


    while !state.window.should_close() { // event handler, while the window is staying open:
        glfw.poll_events(); // clear the events in the event handler cache (and do something with them?)
        state.window.swap_buffers(); // swaps the buffer being rendered to with the buffer that is visible
        for (_, event) in glfw::flush_messages(&events) {
            match event {

                WindowEvent::Key(key,scancode,action,modifiers) => {
                    handle_keys(key,scancode,action,modifiers,&mut state); //guess
                },

                WindowEvent::FramebufferSize(width,height) => {
                    state.update_surface();
                    state.resize((width,height));

                }
                WindowEvent::Pos(..) => {
                    state.update_surface();
                    state.resize(state.size);
                }

                _ => {} //other events
            }
        }

        match state.render() {
            Ok(_) => {},
            /*Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                state.update_surface();
                state.resize(state.size);
            },*/
            //Err(e) => eprintln!("{:?}", e),

            _ => {}
        }
        state.update();
    }
}

