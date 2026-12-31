//! Emulator.

use asoboy::arch::Block;
use asoboy::core::dmg;
use asoboy::core::dmg::boot::Boot;
use wasm_bindgen::prelude::*;

use crate::cart::Cartridge;
use crate::err::{Error, Result};

pub mod audio;
pub mod input;
pub mod video;

/// Game Boy (DMG) emulator model.
///
/// Use [`Self::insert`] to insert a cartridge, and [`Self::cycle`] to emulate a
/// single cycle.
#[derive(Debug)]
#[wasm_bindgen]
pub struct GameBoy(dmg::GameBoy);

#[wasm_bindgen]
impl GameBoy {
    /// Constructs a new `GameBoy`.
    ///
    /// If no boot ROM is provided, the bootup sequence is simulated. This
    /// prepares the emulator to run the contents of a game cartridge.
    ///
    /// New instances behave deterministically, starting from the same state as
    /// after a hard reset. Use [`Self::reset`] for a soft reset.
    ///
    /// # Errors
    ///
    /// Returns an error if the boot ROM is not 256 bytes long.
    #[wasm_bindgen(constructor)]
    pub fn new(boot: Option<Box<[u8]>>) -> Result<GameBoy> {
        let emu = match boot {
            Some(boot) => {
                let boot = <Box<[u8; 0x100]>>::try_from(boot).map_err(|boot| Error::Buf {
                    found: boot.len(),
                    expected: 0x100,
                })?;
                dmg::GameBoy::with(Boot::from(*boot))
            }
            None => dmg::GameBoy::new(),
        };
        Ok(Self(emu))
    }

    /// Clock frequency.
    ///
    /// Crystal oscillator frequency of 4 MiHz, in Hz.
    #[wasm_bindgen(getter)]
    #[must_use]
    #[expect(non_snake_case)]
    pub fn CLOCK() -> u32 {
        dmg::CLOCK
    }
}

#[wasm_bindgen]
impl GameBoy {
    /// Gets the inserted game cartridge, if any.
    ///
    /// The cartridge stays inserted, and shares its memory with the one
    /// returned.
    #[must_use]
    pub fn cart(&self) -> Option<Cartridge> {
        self.0.cart().map(Cartridge)
    }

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
    pub fn eject(&mut self) -> Option<Cartridge> {
        self.0.eject().map(Cartridge)
    }

    /// Emulates a single cycle.
    ///
    /// A single cycle refers to the smallest period of time modelled by the
    /// emulator. This is one quarter of a machine cycle, also referred to as a
    /// T-cycle.
    ///
    /// To accurately synchronize emulated time to wall clock time, this
    /// function should be called [`Self::CLOCK`] times per second.
    pub fn cycle(&mut self) {
        self.0.cycle();
    }

    /// Performs a soft reset.
    ///
    /// Analogous to a reset on real hardware _without toggling power_. Only
    /// some hardware registers are reset, and memory is typically left in its
    /// previous state, which can affect games that depend on it. Any pressed
    /// buttons are released.
    ///
    /// To perform a hard reset, construct a new emulator instance with
    /// [`Self::new`].
    pub fn reset(&mut self) {
        self.0.reset();
    }
}
