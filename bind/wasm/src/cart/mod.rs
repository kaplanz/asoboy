//! Cartridge.

use std::io::Cursor;

use asoboy::core::cart;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

#[cfg(doc)]
use crate::emu::GameBoy;
use crate::err::Result;

pub mod head;

/// Game cartridge.
///
/// Contains the ROM and external RAM, along with any mapper hardware. Use
/// [`GameBoy::insert`] to insert the cartridge into an emulator.
#[derive(Debug)]
#[wasm_bindgen]
pub struct Cartridge(pub(crate) cart::Cartridge);

#[wasm_bindgen]
impl Cartridge {
    /// Constructs a new `Cartridge`.
    ///
    /// Parses the header from the ROM, then initializes the appropriate memory
    /// bank controller.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use [`Self::new_checked`].
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// either be due to invalid header bytes or an unsupported cartridge type.
    #[wasm_bindgen(constructor)]
    pub fn new(rom: &[u8]) -> Result<Cartridge> {
        Ok(Self(cart::Cartridge::new(rom)?))
    }

    /// Constructs a new `Cartridge`, checking for cartridge integrity.
    ///
    /// Parses the header from the ROM, then initializes the appropriate memory
    /// bank controller. The checksums in the header must match the ROM.
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// be due to invalid header bytes, a bad checksum, or an unsupported
    /// cartridge type.
    #[wasm_bindgen(js_name = newChecked)]
    pub fn new_checked(rom: &[u8]) -> Result<Cartridge> {
        Ok(Self(cart::Cartridge::new_checked(rom)?))
    }

    /// Checks if a cartridge can be constructed from a ROM.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use [`Self::new_checked`].
    ///
    /// # Errors
    ///
    /// Returns an error if the ROM contained invalid header bytes, or if the
    /// cartridge type is unsupported.
    pub fn check(rom: &[u8]) -> Result<()> {
        cart::Cartridge::check(rom)?;
        Ok(())
    }

    /// Gets the cartridge's parsed header.
    #[must_use]
    #[expect(clippy::missing_panics_doc)]
    pub fn header(&self) -> Ts<cart::Header> {
        self.0.header().into_ts().expect("error converting header")
    }

    /// Flashes data onto the cartridge's RAM.
    ///
    /// Data beyond the size of the RAM is ignored. If there is less data than
    /// the size of the RAM, the remainder is left unchanged.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation could not be completed, in which case
    /// the RAM is unchanged.
    pub fn flash(&mut self, data: &[u8]) -> Result<()> {
        // Flash data onto RAM
        self.0.flash(&mut Cursor::new(data))?;
        Ok(())
    }

    /// Dumps contents of the cartridge's RAM.
    ///
    /// The amount of data may differ from the RAM size in the header, which
    /// does not include RAM that is built into the mapper.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation could not be completed.
    pub fn dump(&self) -> Result<Vec<u8>> {
        // Dump RAM as data
        let mut data = Vec::new();
        self.0.dump(&mut data)?;
        Ok(data)
    }
}
