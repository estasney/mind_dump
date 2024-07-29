use std::time::{Duration, Instant};

use device_query::{DeviceQuery, DeviceState, Keycode};

pub fn is_shortcut_key_pressed(state: &DeviceState, key: &Keycode) -> bool {
    let keys: Vec<Keycode> = state.get_keys();
    keys.contains(key) && keys.len() == 1
}

pub struct KeyHandler {
    key_pressed_time: Option<Instant>,
    key_held: bool,
    listen_key: Keycode,
    hold_time: Duration,
    device_state: DeviceState,
}

impl KeyHandler {
    pub fn new(listen_key: Keycode, hold_time: Duration) -> Self {
        KeyHandler {
            key_pressed_time: None,
            key_held: false,
            device_state: DeviceState::new(),
            listen_key,
            hold_time,
        }
    }

    pub fn key_tick(&mut self) -> bool {
        // Called when we want to update the state of the key handler
        // We will return true if the key is pressed and held, otherwise false
        let key_pressed = is_shortcut_key_pressed(&self.device_state, &self.listen_key);
        let now = Instant::now();
        return match (key_pressed, self.key_pressed_time, self.key_held) {
            (false, Some(_), true) => {
                // Key released after being held
                self.key_pressed_time = None;
                self.key_held = false;
                println!("Key released after being held");
                false
            }
            (false, Some(t), false) if (now - t) < self.hold_time => {
                // Key released without being held
                self.key_pressed_time = None;
                println!("Key released without being held");
                false
            }
            (true, None, false) => {
                // Key pressed for the first time
                self.key_pressed_time = Some(now);
                println!("Key pressed for the first time");
                false
            }
            (true, Some(t), _) if (now - t) >= self.hold_time => {
                // Key held for the required duration
                self.key_held = true;
                true
            }
            
            _ => false,
        };
    }
}
