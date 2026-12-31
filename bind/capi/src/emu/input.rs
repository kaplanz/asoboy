//! Input.

use std::ffi::c_int;

use asoboy::api::input::{Input, State};
use asoboy::core::dmg::GameBoy;
use asoboy::core::dmg::soc::joy::Button;

use crate::err::{Code, ErrorKind, Result, catch};

/// Presses a button.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_press(emu: *mut GameBoy, button: c_int) -> Code {
    // SAFETY: If not null, `emu` must be a valid emulator.
    catch(|| unsafe { send(emu, button, State::Dn) })
}

/// Releases a button.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_release(emu: *mut GameBoy, button: c_int) -> Code {
    // SAFETY: If not null, `emu` must be a valid emulator.
    catch(|| unsafe { send(emu, button, State::Up) })
}

/// Sends a button event.
///
/// # Errors
///
/// Returns an error if the pointer is null, or if the button is invalid.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
unsafe fn send(emu: *mut GameBoy, button: c_int, state: State) -> Result<()> {
    // SAFETY: If not null, `emu` must be a valid emulator.
    let emu = unsafe { emu.as_mut() }.ok_or(ErrorKind::Null)?;
    let button = match button {
        0 => Button::A,
        1 => Button::B,
        2 => Button::Select,
        3 => Button::Start,
        4 => Button::Right,
        5 => Button::Left,
        6 => Button::Up,
        7 => Button::Down,
        _ => return Err(ErrorKind::Arg),
    };
    emu.recv(Some((button, state).into()));
    Ok(())
}
