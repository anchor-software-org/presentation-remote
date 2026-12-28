use std::{fs::File, io::Write, os::fd::AsFd, time::Instant};

use rustix::fs::{MemfdFlags, memfd_create};
use wayland_client::{
    Connection, Dispatch, EventQueue, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_keyboard::KeymapFormat, wl_registry, wl_seat::WlSeat},
};
use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
    zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1 as Manager,
    zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1 as VirtualKeyboard,
};

use super::{Key, Keyboard, Result};

/// Just our keys at their usual codes, so the user's layout doesn't matter.
const KEYMAP: &str = r#"xkb_keymap {
xkb_keycodes { minimum = 8; maximum = 255;
  <ESC> = 9; <LCTL> = 37; <LFSH> = 50; <B> = 56; <F5> = 71; <PGUP> = 112; <PGDN> = 117; };
xkb_types { include "complete" };
xkb_compatibility { include "complete" };
xkb_symbols {
  key <ESC> { [ Escape ] }; key <LCTL> { [ Control_L ] }; key <LFSH> { [ Shift_L ] };
  key <B> { [ b, B ] }; key <F5> { [ F5 ] }; key <PGUP> { [ Prior ] }; key <PGDN> { [ Next ] };
  modifier_map Control { <LCTL> }; modifier_map Shift { <LFSH> }; };
};
"#;

struct Client;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Client {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
delegate_noop!(Client: ignore WlSeat);
delegate_noop!(Client: Manager);
delegate_noop!(Client: VirtualKeyboard);

pub struct Wayland {
    queue: EventQueue<Client>,
    keyboard: VirtualKeyboard,
    started: Instant,
    modifiers: u32,
}

impl Wayland {
    /// None if the desktop doesn't offer a virtual keyboard.
    pub fn connect() -> Result<Option<Self>> {
        let connection = Connection::connect_to_env()?;
        let (globals, mut queue) = registry_queue_init::<Client>(&connection)?;
        let handle = queue.handle();
        let Ok(manager) = globals.bind::<Manager, _, _>(&handle, 1..=1, ()) else {
            return Ok(None);
        };
        let seat: WlSeat = globals.bind(&handle, 1..=1, ())?;
        let keyboard = manager.create_virtual_keyboard(&seat, &handle, ());

        let mut file = File::from(memfd_create("keymap", MemfdFlags::CLOEXEC)?);
        file.write_all(KEYMAP.as_bytes())?;
        file.write_all(&[0])?;
        keyboard.keymap(KeymapFormat::XkbV1.into(), file.as_fd(), KEYMAP.len() as u32 + 1);
        queue.roundtrip(&mut Client)?;
        Ok(Some(Self { queue, keyboard, started: Instant::now(), modifiers: 0 }))
    }
}

impl Keyboard for Wayland {
    fn set(&mut self, key: Key, down: bool) -> Result<()> {
        let time = self.started.elapsed().as_millis() as u32;
        self.keyboard.key(time, key.codes().0.into(), down.into());
        let modifier = match key {
            Key::Shift => 1,
            Key::Control => 4,
            _ => 0,
        };
        if modifier != 0 {
            self.modifiers ^= modifier;
            self.keyboard.modifiers(self.modifiers, 0, 0, 0);
        }
        self.queue.roundtrip(&mut Client)?;
        Ok(())
    }
}

impl Drop for Wayland {
    fn drop(&mut self) {
        self.keyboard.destroy();
        let _ = self.queue.flush();
    }
}
