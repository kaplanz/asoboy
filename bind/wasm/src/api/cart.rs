//! Cartridge API.

use asoboy::core::cart;
use wasm_bindgen::prelude::*;

use super::GameBoy;

#[wasm_bindgen]
impl GameBoy {
    /// Inserts a game cartridge.
    ///
    /// If a cartridge is already inserted, it will first be
    /// [ejected](Self::eject).
    ///
    /// Transfers ownership of the cartridge to the emulator, which invalidates
    /// `cart`.
    pub fn insert(&mut self, cart: Cartridge) {
        self.0.insert(cart.0);
    }

    /// Ejects the inserted game cartridge, if any.
    ///
    /// The cartridge is destroyed. Returns whether a cartridge was ejected.
    pub fn eject(&mut self) -> bool {
        self.0.eject().is_some()
    }
}

/// Game cartridge.
///
/// Contains the ROM and external RAM, along with any mapper hardware. Use
/// [`GameBoy::insert`] to insert the cartridge into an emulator.
#[derive(Debug)]
#[wasm_bindgen]
pub struct Cartridge(cart::Cartridge);

#[wasm_bindgen]
impl Cartridge {
    /// Constructs a new `Cartridge`.
    ///
    /// Parses the header from the ROM, then initializes the appropriate memory
    /// bank controller.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played.
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// either be due to invalid header bytes or an unsupported cartridge type.
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<Cartridge, JsError> {
        Ok(Self(cart::Cartridge::new(rom)?))
    }
}
