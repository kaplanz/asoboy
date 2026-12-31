//! Video.

use std::ptr;

use asoboy::api::video::Video;
use asoboy::core::dmg::GameBoy;

/// Checks if a frame is ready to be rendered.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_vsync(emu: *const GameBoy) -> bool {
    // SAFETY: If not null, `emu` must be a valid emulator.
    unsafe { emu.as_ref() }.is_some_and(Video::vsync)
}

/// Gets the current video framebuffer.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[must_use]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_frame(emu: *const GameBoy) -> *const u8 {
    // SAFETY: If not null, `emu` must be a valid emulator.
    unsafe { emu.as_ref() }.map_or(ptr::null(), |emu| emu.frame().as_ptr().cast())
}
