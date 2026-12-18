use glfw::{Action, Key, Modifiers, Scancode, WindowEvent};
use crate::structs::state::State;

pub fn handle_keys(key:Key,scancode: Scancode,action: Action,modifiers: Modifiers, state:&mut State) {
    match (key,scancode,action,modifiers) {
        (Key::Escape,_,Action::Press,_) // for some reason Super means command don't ask why
        | (Key::W,_,Action::Press,Modifiers::Super)  => {state.window.set_should_close(true);}
        _ => {}
    }

}