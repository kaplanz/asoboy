//! Playback thread.

use std::thread;
use std::time::Duration;

use anyhow::{Result, anyhow};
use asoboy::api::audio::Sample;
use asoboy::core::dmg;
use log::debug;

use crate::app;
use crate::exe::run::Cli;

mod buffer;
mod filter;

pub use self::buffer::{Reader, Writer, queue};
pub use self::filter::Filter;

/// Audio channel count.
const CHANNELS: usize = 2;

/// Audio sample divider.
///
/// Number of clock cycles between audio samples.
pub const AUDIO: u32 = 32;

/// Audio sample rate (in hertz).
const SAMPLE: u32 = dmg::CLOCK / AUDIO;

/// Audio buffer size (in samples).
const BUFFER: usize = 3 << 10;

/// Audio main.
pub fn main(args: &Cli) -> Result<()> {
    // No-op if muted
    if args.cli.mute {
        debug!("playback disabled");
        return Ok(());
    }

    // Define sample rates
    let ifrq = SAMPLE;
    let ofrq = args.cfg.data.audio.rate;

    // Initialize audio system
    let mut reader = app::data::audio::init(ifrq, ofrq);

    // Define output device parameters
    let params = tinyaudio::OutputDeviceParameters {
        channels_count: CHANNELS,
        sample_rate: ofrq as usize,
        channel_sample_count: BUFFER * ofrq as usize / ifrq as usize,
    };

    // Run output device loop with proper error handling
    let mut audio = tinyaudio::run_output_device(params, move |data| {
        // Retain previous sample if needed
        let mut sample = Sample::default();

        // Play received samples
        for samples in data.chunks_mut(params.channels_count) {
            // Receive next sample
            //
            // If the audio buffer can't produce a next sample, we instead reuse
            // the previous sample, preventing audio "pop."
            sample = reader.pull().unwrap_or(sample);

            // Update the sample value for each output channel
            //
            // Audio channels
            let [lt, rt] = samples else {
                panic!("incorrect number of audio channels")
            };
            *lt = sample.lt;
            *rt = sample.rt;
        }
    })
    .map_err(|err| anyhow!("{err}"))?;

    // Playback loop
    //
    // This exists just to keep the audio alive, and will exit with the
    // application.
    while app::running() {
        // No actual work is done here. Instead, we simply sleep to yield the
        // thread's cycles to more useful work.
        thread::sleep(Duration::from_millis(10));
    }

    // Stop audio
    audio.close();

    Ok(())
}
