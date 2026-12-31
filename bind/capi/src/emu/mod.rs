//! Emulator.

use std::ptr::{self, NonNull};

use asoboy::arch::Block;
use asoboy::core::cart::Cartridge;
use asoboy::core::dmg::GameBoy;
use asoboy::core::dmg::boot::Boot;

use crate::err::{Code, ErrorKind, catch};

pub mod audio;
pub mod input;
pub mod video;

/// Constructs a new emulator.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `boot` is not null, it must be valid for reads of `len` bytes.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_new(boot: *const u8, len: usize, out: *mut *mut GameBoy) -> Code {
    catch(|| {
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        // SAFETY: If not null, `boot` must be valid for reads of `len` bytes.
        let emu = match unsafe { ptr::slice_from_raw_parts(boot, len).as_ref() } {
            Some(boot) => {
                let boot = <[u8; 0x100]>::try_from(boot).map_err(|_| ErrorKind::Buf {
                    found: len,
                    expected: 0x100,
                })?;
                GameBoy::with(Boot::from(boot))
            }
            None => GameBoy::new(),
        };
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(Box::into_raw(Box::new(emu))) };
        Ok(())
    })
}

/// Destroys an emulator instance.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator that is never used
///   again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_free(emu: *mut GameBoy) {
    if !emu.is_null() {
        // SAFETY: `emu` must be a valid emulator, and never used again.
        drop(unsafe { Box::from_raw(emu) });
    }
}

/// Performs a soft reset.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_reset(emu: *mut GameBoy) -> Code {
    catch(|| {
        // SAFETY: If not null, `emu` must be a valid emulator.
        let emu = unsafe { emu.as_mut() }.ok_or(ErrorKind::Null)?;
        emu.reset();
        Ok(())
    })
}

/// Gets the inserted game cartridge, if any.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
/// - If `out` is not null, it must be valid for writes.
/// - `emu` and the returned cartridge must not be used by two threads at once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart(emu: *const GameBoy, out: *mut *mut Cartridge) -> Code {
    catch(|| {
        // SAFETY: If not null, `emu` must be a valid emulator.
        let emu = unsafe { emu.as_ref() }.ok_or(ErrorKind::Null)?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let cart = emu
            .cart()
            .map_or(ptr::null_mut(), |cart| Box::into_raw(Box::new(cart)));
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(cart) };
        Ok(())
    })
}

/// Inserts a game cartridge.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
/// - If `cart` is not null, it must be a valid cartridge that is never used
///   again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_insert(emu: *mut GameBoy, cart: *mut Cartridge) -> Code {
    catch(|| {
        // SAFETY: If not null, `emu` must be a valid emulator.
        let emu = unsafe { emu.as_mut() }.ok_or(ErrorKind::Null)?;
        if cart.is_null() {
            return Err(ErrorKind::Null);
        }
        // SAFETY: `cart` must be a valid cartridge, and never used again.
        emu.insert(*unsafe { Box::from_raw(cart) });
        Ok(())
    })
}

/// Ejects the inserted game cartridge, if any.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_eject(emu: *mut GameBoy, out: *mut *mut Cartridge) -> Code {
    catch(|| {
        // SAFETY: If not null, `emu` must be a valid emulator.
        let emu = unsafe { emu.as_mut() }.ok_or(ErrorKind::Null)?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let cart = emu
            .eject()
            .map_or(ptr::null_mut(), |cart| Box::into_raw(Box::new(cart)));
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(cart) };
        Ok(())
    })
}

/// Emulates a single cycle.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `emu` is not null, it must be a valid emulator not in use elsewhere.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cycle(emu: *mut GameBoy) -> Code {
    catch(|| {
        // SAFETY: If not null, `emu` must be a valid emulator.
        let emu = unsafe { emu.as_mut() }.ok_or(ErrorKind::Null)?;
        emu.cycle();
        Ok(())
    })
}
