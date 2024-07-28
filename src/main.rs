mod audio;

use device_query::{DeviceQuery, DeviceState, Keycode};
use std::thread;
use std::time::{Duration, Instant};

const SHORTCUT_KEY: Keycode = Keycode::F9;
const HOLD_DURATION: Duration = Duration::from_millis(200);

fn is_shortcut_key_pressed(keys: &DeviceState) -> bool {
    let keys: Vec<Keycode> = keys.get_keys();
    keys.contains(&SHORTCUT_KEY) && keys.len() == 1
}
fn main() {
    let device_state = DeviceState::new();
    let mut audio = audio::Audio::new();
    let mut key_pressed_time: Option<Instant> = None;
    let mut key_pressed: bool;
    let mut key_held: bool = false;
    let mut triggered_event: bool = false;

    println!(
        "MindDump is running. Press and hold {} for at least {}ms to trigger the event.",
        SHORTCUT_KEY,
        HOLD_DURATION.as_millis()
    );

    loop {
        key_pressed = is_shortcut_key_pressed(&device_state);

        let now = Instant::now();

        let condition = (key_pressed, key_pressed_time, key_held, triggered_event);

        match condition {
            (false, Some(_), true, true) => {
                println!("Cancelling event trigger.");
                key_pressed_time = None;
                key_held = false;
                triggered_event = false;
            }
            (false, Some(_), true, false) => {
                println!("Cancelling hold.");
                key_pressed_time = None;
                key_held = false;
            }
            (false, Some(_), false, false) => {
                println!("Cancelling press.");
                key_pressed_time = None;
            }
            (false, None, false, false) => {
                // Do nothing
            }
            (true, None, false, false) => {
                println!("Key pressed.");
                key_pressed_time = Some(now);
            }
            (true, Some(t), false, false) if (now - t) > HOLD_DURATION => {
                println!("Key held for at {}ms", t.elapsed().as_millis());
                key_held = true;
            }
            (true, Some(t), false, false) => {
                // Do nothing
                println!("Key held for {}ms", t.elapsed().as_millis());
            }
            (true, Some(_), true, false) => {
                println!("Key held, start recording");
                // triggered_event = trigger_event();
                audio.start();

                while is_shortcut_key_pressed(&device_state) {
                    thread::sleep(Duration::from_millis(100));
                }

                println!("Event finished.");
                audio.stop();

                key_pressed_time = None;
                key_held = false;
            }
            (true, Some(_), true, true) => {
                println!("Key held, event already triggered.");
            }
            _ => {
                println!("Unknown condition.");
            }
        }

        thread::sleep(Duration::from_millis(100));
    }
}

// mod audio;
//
// use std::thread;
// use std::time::Duration;
//
// fn main() {
//     let mut audio = audio::Audio::new();
//     audio.start();
//
//     // Let it run for 10 seconds
//     thread::sleep(Duration::from_secs(10));
//
//     audio.stop();
// }
