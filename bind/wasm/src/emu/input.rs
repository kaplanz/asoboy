//! Input.

use asoboy::api::input::{Input, State};
use asoboy::core::dmg::soc::joy::Button;
use tsify::Ts;
use wasm_bindgen::prelude::*;

use super::GameBoy;
use crate::err::Result;

#[wasm_bindgen]
impl GameBoy {
    /// Presses a button.
    ///
    /// Takes effect on the next call to [`Self::cycle`]. If the button is
    /// already pressed, this is a no-op.
    ///
    /// # Errors
    ///
    /// Returns an error if the button is invalid.
    pub fn press(&mut self, button: &Ts<Button>) -> Result<()> {
        self.send(button, State::Dn)
    }

    /// Releases a button.
    ///
    /// Takes effect on the next call to [`Self::cycle`]. If the button is not
    /// pressed, this is a no-op.
    ///
    /// # Errors
    ///
    /// Returns an error if the button is invalid.
    pub fn release(&mut self, button: &Ts<Button>) -> Result<()> {
        self.send(button, State::Up)
    }
}

impl GameBoy {
    /// Sends a button event.
    ///
    /// # Errors
    ///
    /// Returns an error if the button is invalid.
    fn send(&mut self, button: &Ts<Button>, state: State) -> Result<()> {
        let button = button.to_rust()?;
        self.0.recv(Some((button, state).into()));
        Ok(())
    }
}
