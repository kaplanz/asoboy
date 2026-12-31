//! Audio.

use asoboy::api::audio::{Audio, Sample};
use tsify::{Ts, Tsify};
use wasm_bindgen::prelude::*;

use super::GameBoy;

#[wasm_bindgen]
impl GameBoy {
    /// Samples audio output.
    ///
    /// Returns an audio sample with internal channels already mixed. Call this
    /// as needed to obtain the desired output sample rate.
    #[must_use]
    #[expect(clippy::missing_panics_doc)]
    pub fn sample(&self) -> Ts<Sample> {
        self.0
            .sample()
            .mix()
            .into_ts()
            .expect("error converting sample")
    }
}
