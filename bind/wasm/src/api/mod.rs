//! Emulator API.

use asoboy::arch::Block;
use asoboy::core::dmg;
use wasm_bindgen::prelude::*;

pub mod audio;
pub mod cart;
pub mod joypad;
pub mod video;

/// Game Boy (DMG) emulator model.
///
/// Use [`Self::insert`] to insert a cartridge, and [`Self::cycle`] to emulate a
/// single cycle.
#[derive(Debug, Default)]
#[wasm_bindgen(inspectable)]
pub struct GameBoy(dmg::GameBoy);

#[wasm_bindgen]
impl GameBoy {
    /// Constructs a new `GameBoy`.
    ///
    /// The bootup sequence is simulated. This prepares the emulator to run the
    /// contents of a game cartridge.
    ///
    /// New instances behave deterministically, starting from the same state as
    /// after a hard reset. Use [`Self::reset`] for a soft reset.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self(dmg::GameBoy::new())
    }
}

#[wasm_bindgen]
impl GameBoy {
    /// Checks if the CPU is running.
    ///
    /// This is `false` while the CPU is halted or stopped. Keep calling
    /// [`Self::cycle`] regardless, as the CPU can only wake up while the
    /// emulator is being cycled.
    #[must_use]
    pub fn ready(&self) -> bool {
        self.0.ready()
    }

    /// Emulates a single cycle.
    ///
    /// A single cycle refers to the smallest period of time modelled by the
    /// emulator. This is one quarter of a machine cycle, also referred to as a
    /// T-cycle.
    ///
    /// To accurately synchronize emulated time to wall clock time, this
    /// function should be called 4,194,304 times per second (or at a frequency
    /// of 4 MiHz).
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
