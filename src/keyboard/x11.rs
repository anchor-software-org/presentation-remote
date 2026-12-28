use x11rb::{
    connection::Connection,
    protocol::{xproto, xproto::ConnectionExt as _, xtest::ConnectionExt as _},
    rust_connection::RustConnection,
    wrapper::ConnectionExt as _,
};

use super::{Key, Keyboard, Result};

pub struct X11 {
    connection: RustConnection,
}

impl X11 {
    pub fn connect() -> Result<Self> {
        let (connection, _) = x11rb::connect(None)?;
        connection.xtest_get_version(2, 2)?.reply()?;
        Ok(Self { connection })
    }

    /// Which physical key has this symbol, in the current keyboard layout.
    fn keycode(&self, symbol: u32) -> Result<u8> {
        let setup = self.connection.setup();
        let count = setup.max_keycode - setup.min_keycode + 1;
        let map = self.connection.get_keyboard_mapping(setup.min_keycode, count)?.reply()?;
        map.keysyms
            .chunks(map.keysyms_per_keycode.max(1).into())
            .position(|symbols| symbols.first() == Some(&symbol))
            .map(|index| setup.min_keycode + index as u8)
            .ok_or_else(|| "your keyboard layout doesn't have it".into())
    }
}

impl Keyboard for X11 {
    fn set(&mut self, key: Key, down: bool) -> Result<()> {
        let code = self.keycode(key.codes().1)?;
        let kind = if down { xproto::KEY_PRESS_EVENT } else { xproto::KEY_RELEASE_EVENT };
        self.connection.xtest_fake_input(kind, code, 0, x11rb::NONE, 0, 0, 0)?.check()?;
        Ok(self.connection.sync()?)
    }
}
