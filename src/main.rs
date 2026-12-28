//! Changes slides on the PC by pressing the keys a clicker would, and times the talk.

mod keyboard;
mod remote;
mod timer;

use std::{
    io::stdin,
    sync::mpsc::{self, RecvTimeoutError},
    thread,
    time::{Duration, Instant},
};

use serde_json::{Value, json};

use keyboard::Status;
use remote::Remote;

enum Event {
    Message(Value),
    Keyboard(Status),
    Closed,
}

fn main() {
    let (events, inbox) = mpsc::channel();
    let input = events.clone();
    thread::spawn(move || {
        for line in stdin().lines().map_while(Result::ok) {
            if let Ok(message) = serde_json::from_str(&line) {
                let _ = input.send(Event::Message(message));
            }
        }
        let _ = input.send(Event::Closed);
    });
    let keys = keyboard::start(move |status| drop(events.send(Event::Keyboard(status))));

    let mut remote = Remote::default();
    loop {
        println!("{}", json!({"type": "ui", "tree": remote.view(Instant::now())}));
        let event = match remote.timer.until_next_second(Instant::now()) {
            Some(wait) => inbox.recv_timeout(wait),
            None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match event {
            Ok(Event::Message(message)) => {
                if let Some(shortcut) = remote.handle(&message, Instant::now()) {
                    let _ = keys.send(shortcut);
                }
            }
            Ok(Event::Keyboard(status)) => remote.keyboard = status,
            Err(RecvTimeoutError::Timeout) => {
                if remote.time_alert(Instant::now()) {
                    println!("{}", json!({"type": "haptic", "effect": "heavy"}));
                }
            }
            Ok(Event::Closed) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // Let a key that is being pressed come back up.
    drop(keys);
    thread::sleep(Duration::from_millis(50));
}
