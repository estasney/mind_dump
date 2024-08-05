use std::time::{Duration, Instant};

use device_query::{DeviceQuery, DeviceState, Keycode};

pub fn is_shortcut_key_pressed(state: &DeviceState, shortcut_keys: &Vec<Keycode>) -> bool {
    let keys: Vec<Keycode> = state.get_keys();
    shortcut_keys.iter().all(|key| keys.contains(key))
}

pub struct KeyHandler {
    key_pressed_time: Option<Instant>,
    key_held: bool,
    listen_keys: Vec<Keycode>,
    hold_time: Duration,
    device_state: DeviceState,
}

impl KeyHandler {
    pub fn new(listen_keys: Vec<Keycode>, hold_time: Duration) -> Self {
        KeyHandler {
            key_pressed_time: None,
            key_held: false,
            device_state: DeviceState::new(),
            listen_keys,
            hold_time,
        }
    }

    fn key_timed_tick(&mut self) -> bool {
        // Internally, called when we have a non-zero duration
        let key_pressed = is_shortcut_key_pressed(&self.device_state, &self.listen_keys);
        let now = Instant::now();
        return match (key_pressed, self.key_pressed_time, self.key_held) {
            (false, Some(_), true) => {
                // Key released after being held
                self.key_pressed_time = None;
                self.key_held = false;

                false
            }
            (false, Some(t), false) if (now - t) < self.hold_time => {
                // Key released without being held
                self.key_pressed_time = None;

                false
            }
            (true, None, false) => {
                // Key pressed for the first time
                self.key_pressed_time = Some(now);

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

    fn key_untimed_tick(&mut self) -> bool {
        // Internally, called when we have a zero duration
        let key_pressed = is_shortcut_key_pressed(&self.device_state, &self.listen_keys);
        return match (key_pressed, self.key_held) {
            (false, true) => {
                // Key released after being held
                self.key_held = false;
                false
            }

            (true, _) => {
                // Key pressed for the first time
                self.key_held = true;
                true
            }

            _ => false,
        };
    }

    pub fn key_tick(&mut self) -> bool {
        // Called when we want to update the state of the key handler
        // We will return true if the key is pressed and held, otherwise false
        if self.hold_time.as_millis() == 0 {
            // return is_shortcut_key_pressed(&self.device_state, &self.listen_keys);
            return self.key_timed_tick();
        } else {
            return self.key_untimed_tick();
        }
    }
}
