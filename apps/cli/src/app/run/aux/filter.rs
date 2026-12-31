//! Audio sample filter.

use asoboy::api::audio::Sample;
use asoboy::core::dmg;

use super::buffer::QUEUE;

/// Audio sample filter.
///
/// Averages samples to a fixed rate of [`SAMPLE`](super::SAMPLE), whatever the
/// speed of the emulator.
#[derive(Clone, Debug, Default)]
pub struct Filter {
    /// Fractional accumulator.
    acc: u32,
    /// Weighted total of samples awaiting output.
    sum: Sample,
}

impl Filter {
    /// Pushes a sample taken at the provided clock frequency.
    ///
    /// # Returns
    ///
    /// Samples to output, if any are due. Each is the average of all samples
    /// over its duration, weighted by time.
    #[expect(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    pub fn push(&mut self, sample: Sample, freq: u32) -> impl Iterator<Item = Sample> + use<> {
        // Count due outputs
        //
        // Each sample is worth `AUDIO / freq` seconds, and each output is worth
        // `1 / SAMPLE` seconds. Scaling both by `SAMPLE * freq` allows for
        // integer arithmetic, as `SAMPLE * AUDIO` is the clock frequency.
        let freq = freq.max(1);
        let next = u64::from(self.acc) + u64::from(dmg::CLOCK);
        let count = (next / u64::from(freq)) as usize;

        // Average samples
        //
        // A sample may straddle several outputs. The first uses only what it
        // still needs, which is nothing if the speed has since dropped far
        // enough. What is left after the last is kept for the next.
        let need = freq.saturating_sub(self.acc).min(dmg::CLOCK);
        self.sum = self.sum.clone() + sample.clone() * need as f32;
        let out = self.sum.clone() / freq.max(self.acc) as f32;
        self.acc = (next % u64::from(freq)) as u32;
        if count > 0 {
            self.sum = sample.clone() * self.acc as f32;
        }

        // Limit outputs to what can be queued
        (0..count.min(QUEUE)).map(move |idx| if idx == 0 { &out } else { &sample }.clone())
    }
}
