//! Joypad API.

use asoboy::api::input::{Input, State};
use asoboy::core::dmg::soc::joy::Button;

use super::GameBoy;

#[uniffi::export]
impl GameBoy {
    /// Presses a button.
    ///
    /// Takes effect on the next call to [`Self::cycle`]. If the button is
    /// already pressed, this is a no-op.
    #[uniffi::method]
    pub fn press(&self, key: Button) {
        self.inner.write().recv(Some((key, State::Dn).into()));
    }

    /// Releases a button.
    ///
    /// Takes effect on the next call to [`Self::cycle`]. If the button is not
    /// pressed, this is a no-op.
    #[uniffi::method]
    pub fn release(&self, key: Button) {
        self.inner.write().recv(Some((key, State::Up).into()));
    }
}

/// Joypad inputs.
///
/// See [`asoboy::core::dmg::Button`].
#[uniffi::remote(Enum)]
pub enum Button {
    A,
    B,
    Select,
    Start,
    Right,
    Left,
    Up,
    Down,
}
