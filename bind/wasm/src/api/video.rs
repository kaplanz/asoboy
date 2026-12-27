//! Video API.

use asoboy::api::video::Video;
use wasm_bindgen::prelude::*;

use super::GameBoy;

#[wasm_bindgen]
impl GameBoy {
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
    /// If called before [vsync](Self::vsync), the frame may be partially drawn.
    ///
    /// # Format
    ///
    /// Pixels are stored in row-major order, as 144 rows of 160 pixels. Values
    /// range from 0 (lightest) to 3 (darkest).
    ///
    /// For example, to get the 20th pixel of the 16th line, you would access
    /// the `(15 * 160) + 20 = 2420`th element of the frame (zero indexed) as
    /// `frame[2419]`.
    #[must_use]
    pub fn frame(&self) -> js_sys::Uint8Array {
        js_sys::Uint8Array::from(
            self.0
                .frame()
                .iter()
                .map(|&pix| pix as u8)
                .collect::<Box<[u8]>>()
                .as_ref(),
        )
    }
}
