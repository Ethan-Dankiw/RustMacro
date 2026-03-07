use input_linux::KeyState;

pub mod keyboard;
pub mod mouse;
mod device;
mod uinput;


pub fn stringify_key_state(state: KeyState) -> &'static str {
    match state {
        KeyState::PRESSED => "PRESSED",
        KeyState::RELEASED => "RELEASED",
        KeyState::AUTOREPEAT => "AUTO-REPEAT",
        _ => "UNKNOWN",
    }
}