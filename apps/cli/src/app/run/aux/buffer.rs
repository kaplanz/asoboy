//! Audio sample buffers.

use std::ops::Range;

use asoboy::api::audio::Sample;
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::{HeapCons as Cons, HeapProd as Prod, HeapRb as Ring};
use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{
    Async,
    FixedAsync,
    Resampler,
    SincInterpolationParameters,
    SincInterpolationType,
    WindowFunction,
};

use super::CHANNELS;

/// Audio queue capacity (in samples).
pub const QUEUE: usize = 1 << 13;

/// Audio resample block (in samples).
const BLOCK: usize = 1 << 9;

/// Creates a new audio queue, returning the writer/reader halves.
///
/// Samples pushed to the [`Writer`] at `ifrq` are pulled from the [`Reader`] at
/// `ofrq`.
pub fn queue(ifrq: u32, ofrq: u32) -> (Writer, Reader) {
    let (prod, cons) = Ring::new(QUEUE).split();
    (Writer { ring: prod }, Reader::new(cons, ifrq, ofrq))
}

/// Audio sample writer.
pub struct Writer {
    /// Sample producer.
    ring: Prod<Sample>,
}

impl Writer {
    /// Pushes a sample to the queue.
    ///
    /// # Returns
    ///
    /// Whether the sample was added, or `false` if the queue is full.
    pub fn push(&mut self, sample: Sample) -> bool {
        self.ring.try_push(sample).is_ok()
    }
}

/// Audio sample reader.
pub struct Reader {
    /// Sample consumer.
    ring: Cons<Sample>,
    /// Sample rate converter.
    sinc: Async<f32>,
    /// Working buffer input.
    iwrk: Vec<Vec<f32>>,
    /// Working buffer output.
    owrk: Vec<Vec<f32>>,
    /// Resampled frames.
    ///
    /// Range of the working buffer output that is yet to be pulled.
    rest: Range<usize>,
    /// Wait for samples.
    ///
    /// Raised once the queue runs dry, and lowered once it is half full.
    wait: bool,
}

impl Reader {
    /// Constructs a new `Reader`.
    fn new(ring: Cons<Sample>, ifrq: u32, ofrq: u32) -> Self {
        // Configure resampler parameters optimized for Game Boy audio
        let params = SincInterpolationParameters {
            sinc_len: 128,
            f_cutoff: Some(0.95),
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: WindowFunction::BlackmanHarris2,
        };

        // Create the resampler with appropriate parameters
        let sinc = Async::<f32>::new_sinc(
            f64::from(ofrq) / f64::from(ifrq),
            1.0,
            &params,
            BLOCK,
            CHANNELS,
            FixedAsync::Input,
        )
        .unwrap();

        // Create working buffers for the resampler
        let iwrk = vec![vec![0.0; sinc.input_frames_max()]; CHANNELS];
        let owrk = vec![vec![0.0; sinc.output_frames_max()]; CHANNELS];

        Self {
            ring,
            sinc,
            iwrk,
            owrk,
            rest: 0..0,
            wait: true,
        }
    }

    /// Pulls a sample from the queue, resampled to the output rate.
    ///
    /// # Note
    ///
    /// Processes the next block once the last has been pulled.
    ///
    /// # Returns
    ///
    /// An audio sample if available, or `None` while waiting for the queue to
    /// fill.
    pub fn pull(&mut self) -> Option<Sample> {
        // Process when we have run out of samples
        if self.rest.is_empty() {
            let need = if self.wait { QUEUE / 2 } else { BLOCK };
            self.wait = self.ring.occupied_len() < need;
            if !self.wait {
                self.process();
            }
        }

        self.rest.next().map(|idx| Sample {
            lt: self.owrk[0][idx],
            rt: self.owrk[1][idx],
        })
    }

    /// Processes a block of samples from the queue using the resampler.
    fn process(&mut self) {
        // Fill resampler input buffer from our sample queue
        for (idx, sample) in self.ring.pop_iter().take(BLOCK).enumerate() {
            self.iwrk[0][idx] = sample.lt;
            self.iwrk[1][idx] = sample.rt;
        }

        // Perform resampling
        let ibuf = SequentialSliceOfVecs::new(&self.iwrk, CHANNELS, BLOCK).unwrap();
        let olen = self.owrk[0].len();
        let mut obuf = SequentialSliceOfVecs::new_mut(&mut self.owrk, CHANNELS, olen).unwrap();
        let (_, count) = self
            .sinc
            .process_into_buffer(&ibuf, &mut obuf, None)
            .unwrap();

        // Update frames available to pull
        self.rest = 0..count;
    }
}
