//! Presses keys on this PC, in whichever way the desktop allows.

mod portal;
mod wayland;
mod x11;

use std::{
    env,
    error::Error,
    sync::mpsc::{self, Sender},
    thread,
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Keys to hold together, in order.
pub type Shortcut = &'static [Key];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Escape,
    Control,
    Shift,
    B,
    F5,
    PageUp,
    PageDown,
}

impl Key {
    /// Linux key code and X11 key symbol.
    fn codes(self) -> (u8, u32) {
        match self {
            Key::Escape => (1, 0xff1b),
            Key::Control => (29, 0xffe3),
            Key::Shift => (42, 0xffe1),
            Key::B => (48, 0x62),
            Key::F5 => (63, 0xffc2),
            Key::PageUp => (104, 0xff55),
            Key::PageDown => (109, 0xff56),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Status {
    #[default]
    Ready,
    AskingPermission,
    Failed(String),
}

trait Keyboard {
    fn set(&mut self, key: Key, down: bool) -> Result<()>;
}

fn connect(report: &impl Fn(Status)) -> Result<Box<dyn Keyboard>> {
    if env::var_os("WAYLAND_DISPLAY").is_none() {
        return Ok(Box::new(x11::X11::connect()?));
    }
    if let Some(keyboard) = wayland::Wayland::connect()? {
        return Ok(Box::new(keyboard));
    }
    // GNOME and KDE don't offer a virtual keyboard, but let you allow remote control.
    report(Status::AskingPermission);
    Ok(Box::new(portal::Portal::connect()?))
}

fn press(keyboard: &mut dyn Keyboard, shortcut: Shortcut) -> Result<()> {
    let mut result = Ok(());
    let mut held = Vec::new();
    for &key in shortcut {
        result = keyboard.set(key, true);
        if result.is_err() {
            break;
        }
        held.push(key);
    }
    thread::sleep(Duration::from_millis(15));
    // Always let go, so a failure can't leave Ctrl held down.
    for key in held.into_iter().rev() {
        result = result.and(keyboard.set(key, false));
    }
    result
}

/// Takes shortcuts to press, and reconnects after a failure.
pub fn start(report: impl Fn(Status) + Send + 'static) -> Sender<Shortcut> {
    let (sender, shortcuts) = mpsc::channel();
    thread::spawn(move || {
        // On a PC with no keyboard attached, programs need a moment to notice ours, so connect
        // early. The others wait for the first press, as GNOME and KDE ask for permission.
        let mut keyboard = wayland::Wayland::connect()
            .ok()
            .flatten()
            .map(|keyboard| Box::new(keyboard) as Box<dyn Keyboard>);
        for shortcut in shortcuts {
            let asked = keyboard.is_none();
            let result = match &mut keyboard {
                Some(keyboard) => press(keyboard.as_mut(), shortcut),
                None => connect(&report).and_then(|new| press(keyboard.insert(new).as_mut(), shortcut)),
            };
            match result {
                Ok(()) if asked => report(Status::Ready),
                Ok(()) => {}
                Err(error) => {
                    eprintln!("{error}");
                    keyboard = None;
                    report(Status::Failed(format!("Couldn't press the key: {error}")));
                }
            }
        }
    });
    sender
}
