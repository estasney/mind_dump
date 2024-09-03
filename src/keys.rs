use crossterm::cursor::MoveToColumn;
use crossterm::style::Print;
use crossterm::terminal::{Clear, ClearType};
use crossterm::{execute, queue};
use device_query::{DeviceQuery, DeviceState, Keycode};
use std::io::{stdout, Write};
use std::{io, thread, time};

fn is_shortcut_key_pressed(state: &DeviceState, shortcut_keys: &[Keycode]) -> bool {
    // TODO Use sets
    let keys = state.get_keys();
    shortcut_keys.iter().all(|key| keys.contains(key))
}

pub fn listen_for_start(
    listen_keys: &[Keycode],
    hold_time: time::Duration,
) -> thread::JoinHandle<io::Result<()>> {
    let listen_keys = listen_keys.to_vec();

    if hold_time.as_millis() == 0 {
        return thread::spawn(move || {
            let device_state = DeviceState::new();
            loop {
                let is_key_pressed = is_shortcut_key_pressed(&device_state, &listen_keys);
                if is_key_pressed {
                    break;
                }
                thread::sleep(time::Duration::from_millis(20));
            }
            Ok(())
        });
    }

    let dot_time = hold_time.as_millis() as u64 / 3;

    thread::spawn(move || {
        let mut key_pressed_time: Option<time::Instant> = None;
        let device_state = DeviceState::new();
        let mut stdout = stdout();
        loop {
            let is_key_pressed = is_shortcut_key_pressed(&device_state, &listen_keys);
            match (is_key_pressed, key_pressed_time) {
                (false, _) => {
                    // Nothing to do
                }
                (true, None) => {
                    // Mark the time the key was pressed
                    key_pressed_time = Some(std::time::Instant::now());
                    execute!(stdout, Print("Continue holding to start recording")).unwrap();
                    // stdout.flush().unwrap();
                }
                (true, Some(t)) if (std::time::Instant::now() - t) >= hold_time => break,
                _ => {
                    execute!(stdout, Print(".")).unwrap();
                    thread::sleep(std::time::Duration::from_millis(dot_time));
                }
            }
        }

        // Done listening now return OK
        queue!(stdout, Clear(ClearType::CurrentLine)).unwrap();
        queue!(stdout, MoveToColumn(0)).unwrap();
        io::stdout().flush().unwrap();
        Ok(())
    })
}

pub fn start_key_release_thread(listen_keys: &[Keycode]) -> thread::JoinHandle<io::Result<()>> {
    // This will get passed to audio capture thread
    let listen_keys = listen_keys.to_vec();
    thread::spawn(move || {
        let device_state = DeviceState::new();
        loop {
            let is_key_pressed = is_shortcut_key_pressed(&device_state, &listen_keys);
            if is_key_pressed {
                thread::sleep(time::Duration::from_millis(10));
            } else {
                break;
            }
        }

        // Done listening now return OK
        Ok(())
    })
}
