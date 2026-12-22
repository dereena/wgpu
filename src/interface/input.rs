use crate::state::State;
use glfw::{Action, GlfwReceiver, Key, Modifiers, MouseButton, Scancode, WindowEvent};
use glam::Vec2;
use crate::consts::FIXED_DT;
use crate::interface::camera::{px_world_scale, Camera};

pub fn handle_events(events:&GlfwReceiver<(f64, WindowEvent)>, mouse_held:&mut bool, cursor_position: &mut Vec2, state:&mut State) {
    for (_, event) in glfw::flush_messages(&events) {
        state.egui.on_event(&event, state.window);
        // true while the pointer/keyboard belongs to the UI, so the camera should ignore it
        let ui_pointer = state.egui.context.egui_wants_pointer_input();
        let ui_keyboard = state.egui.context.egui_wants_keyboard_input();

        match event {
            WindowEvent::Key(key, scancode, action, modifiers) => {
                if !ui_keyboard || key == Key::Escape {
                    handle_keys(key, scancode, action, modifiers, state); //guess
                }
            },
            WindowEvent::FramebufferSize(width, height) => {
                state.update_surface();
                state.size = state.window.get_size();
                state.resize((width, height));
            }
            WindowEvent::Pos(..) => {
                state.update_surface();
                state.resize(state.framebuffer_size);
            }
            WindowEvent::MouseButton(mouse_button, action, ..) => {
                // don't start a camera drag on the UI, but always honor releases
                if !ui_pointer || action == Action::Release {
                    handle_mouse_press(mouse_button, action, mouse_held)
                }
            }
            WindowEvent::CursorPos(x, y) => { handle_mouse_move(x, y, mouse_held, cursor_position, state) }
            WindowEvent::Scroll(_, y) if !ui_pointer => { handle_mouse_scroll(y, state) }
            _ => {} //other events
        }
    }
}


fn handle_keys(key: Key, scancode: Scancode,action: Action,modifiers: Modifiers, state:&mut State) {
    match (key,scancode,action,modifiers) {
        (Key::Escape,_,Action::Press,_) // for some reason Super means command don't ask why
        | (Key::W,_,Action::Press,Modifiers::Super)  => {state.window.set_should_close(true);}
        (Key::P,_,Action::Press,_) => {state.print_data()}
        (Key::Space,_,Action::Press,_) => { state.paused = !state.paused }
        (Key::C,_,Action::Press,_) => {
            state.camera = Camera::new();
            state.update_camera();
        }
        (Key::R,_,Action::Press,_) => { state.reset_buffers(); }
        (Key::L,_,Action::Press,_) => { state.accumulated_dt += FIXED_DT; state.gpu_uniform.accumulated_dt += FIXED_DT }
        (Key::T,_,Action::Press,_) => { state.timescale = 1.0; }

        _ => {}
    }
}

fn handle_mouse_press(mouse_button: MouseButton, action: Action, mouse_held:&mut bool) {
    if mouse_button == MouseButton::Button1 {
        match action {
            Action::Press => {*mouse_held = true;}
            Action::Release => {*mouse_held = false;}
            _ => {}
        }
    }
}

fn handle_mouse_move(x:f64,y:f64, mouse_held:&mut bool, old_position:&mut Vec2, state:&mut State) {
    let current_position = Vec2::new(x as f32,y as f32);
    let screen_size = state.size;
    if *mouse_held {
        let delta_position_px:Vec2 = current_position - *old_position;
        let delta_position_world = px_world_scale(&delta_position_px,screen_size);
        state.camera.target = state.camera.target + delta_position_world;
        state.update_camera();
    }
    *old_position = current_position;
}

fn handle_mouse_scroll(y:f64, state:&mut State) {
    let cursor_pos_f64 = state.window.get_cursor_pos();
    let cursor_pos:Vec2 = Vec2::new(cursor_pos_f64.0 as f32,cursor_pos_f64.1 as f32);
    state.camera.zoom(cursor_pos,y as f32, state.size);
    state.update_camera();
}

