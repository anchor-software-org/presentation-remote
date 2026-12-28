use std::{env, fs, path::PathBuf};

use ashpd::{
    Error,
    desktop::{
        PersistMode, ResponseError, Session,
        remote_desktop::{DeviceType, KeyState, RemoteDesktop},
    },
};
use async_io::block_on;

use super::{Key, Keyboard, Result};

pub struct Portal {
    desktop: RemoteDesktop<'static>,
    session: Session<'static, RemoteDesktop<'static>>,
}

impl Portal {
    /// Waits for the user to answer the desktop's permission window.
    pub fn connect() -> Result<Self> {
        block_on(async {
            let desktop = RemoteDesktop::new().await?;
            let session = desktop.create_session().await?;
            // The desktop gives us this token so it only has to ask once.
            let file = token_file();
            let token = file.as_ref().and_then(|file| fs::read_to_string(file).ok());
            let remember = PersistMode::ExplicitlyRevoked;
            desktop
                .select_devices(&session, DeviceType::Keyboard.into(), token.as_deref(), remember)
                .await?
                .response()?;
            let allowed = match desktop.start(&session, None).await?.response() {
                Err(Error::Response(ResponseError::Cancelled)) => {
                    return Err("remote control wasn't allowed on your PC".into());
                }
                answer => answer?,
            };
            if !allowed.devices().contains(DeviceType::Keyboard) {
                return Err("keyboard control wasn't allowed".into());
            }
            if let (Some(file), Some(token)) = (file, allowed.restore_token()) {
                let saved = fs::create_dir_all(file.parent().unwrap())
                    .and_then(|()| fs::write(&file, token));
                if let Err(error) = saved {
                    eprintln!("cannot remember the permission: {error}");
                }
            }
            Ok(Self { desktop, session })
        })
    }
}

fn token_file() -> Option<PathBuf> {
    let state = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(env::var_os("HOME")?).join(".local/state")))?;
    Some(state.join("anchor-presentation-remote/token"))
}

impl Keyboard for Portal {
    fn set(&mut self, key: Key, down: bool) -> Result<()> {
        let state = if down { KeyState::Pressed } else { KeyState::Released };
        let symbol = key.codes().1 as i32;
        Ok(block_on(self.desktop.notify_keyboard_keysym(&self.session, symbol, state))?)
    }
}
