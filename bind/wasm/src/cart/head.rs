//! Cartridge header.

use asoboy::core::cart::{self, head};
use wasm_bindgen::prelude::*;

use super::Cartridge;
use crate::err::Result;

#[wasm_bindgen]
impl Cartridge {
    /// Calculates the header checksum.
    ///
    /// An 8-bit checksum computed from the cartridge header bytes.
    ///
    /// # Errors
    ///
    /// Returns an error if the ROM is missing header bytes.
    pub fn hchk(rom: &[u8]) -> Result<u8> {
        Ok(head::hchk(borrow_rom(rom)?))
    }

    /// Calculates the global checksum.
    ///
    /// A 16-bit checksum computed from the entire cartridge ROM (excluding the
    /// two bytes of the checksum itself). This checksum is not usually
    /// verified.
    ///
    /// # Errors
    ///
    /// Returns an error if the ROM is missing header bytes.
    pub fn gchk(rom: &[u8]) -> Result<u16> {
        Ok(head::gchk(borrow_rom(rom)?))
    }
}

/// Borrows a ROM that is long enough to contain a header.
///
/// # Errors
///
/// Returns an error if the ROM is too short.
fn borrow_rom(rom: &[u8]) -> Result<&[u8]> {
    if rom.len() < 0x150 {
        return Err(cart::Error::from(head::Error::Missing).into());
    }
    Ok(rom)
}
