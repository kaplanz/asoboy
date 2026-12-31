//! Video.

use asoboy::api::video::{Aspect, Video};
use asoboy::core::dmg;
use asoboy::core::dmg::soc::ppu;
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

use super::GameBoy;

#[wasm_bindgen]
impl GameBoy {
    /// Clock cycles per frame.
    ///
    /// Video frame refresh occurs every 70,224 clock cycles. When running at
    /// the full 4 MiHz, this equates to a frequency of ~59.7275 Hz.
    #[wasm_bindgen(getter)]
    #[must_use]
    #[expect(non_snake_case)]
    pub fn FRAME() -> u32 {
        ppu::FRAME
    }

    /// Video output resolution.
    #[wasm_bindgen(getter)]
    #[must_use]
    #[expect(clippy::missing_panics_doc, non_snake_case)]
    pub fn LCD() -> Ts<Aspect> {
        <dmg::GameBoy as Video>::SIZE
            .into_ts()
            .expect("error converting aspect")
    }

    /// Checks if a frame is ready to be rendered.
    ///
    /// While the display is enabled, this is true for exactly one cycle out of
    /// every 70,224.
    #[must_use]
    pub fn vsync(&self) -> bool {
        self.0.vsync()
    }

    /// Gets the current video framebuffer.
    ///
    /// If called before [`Self::vsync`] is true, the frame may be partially
    /// drawn.
    ///
    /// Pixels are stored in row-major order, as `LCD.ht` rows of `LCD.wd`
    /// pixels. Values range from 0 (lightest) to 3 (darkest).
    #[must_use]
    pub fn frame(&self) -> Vec<u8> {
        self.0.frame().iter().map(|&pix| pix as u8).collect()
    }
}
