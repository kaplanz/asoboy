//! Audio.

use asoboy::api::audio::{self, Audio};
use asoboy::core::dmg::GameBoy;

/// Audio sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Sample {
    /// Left channel.
    pub lt: f32,
    /// Right channel.
    pub rt: f32,
}

impl From<audio::Sample> for Sample {
    fn from(audio::Sample { lt, rt }: audio::Sample) -> Self {
        Self { lt, rt }
    }
}

/// Samples audio output.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_sample(emu: *const GameBoy) -> Sample {
    // SAFETY: If not null, `emu` must be a valid emulator.
    unsafe { emu.as_ref() }.map_or_else(Sample::default, |emu| emu.sample().mix().into())
}
