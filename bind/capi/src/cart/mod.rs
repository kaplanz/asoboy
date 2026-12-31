//! Cartridge.

use std::io::Cursor;
use std::ptr::{self, NonNull};

use asoboy::core::cart::Cartridge;

use crate::err::{Code, ErrorKind, catch};

pub mod head;

use self::head::Header;

/// Constructs a new cartridge.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_new(
    rom: *const u8,
    len: usize,
    out: *mut *mut Cartridge,
) -> Code {
    catch(|| {
        // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
        let rom = unsafe { ptr::slice_from_raw_parts(rom, len).as_ref() }.ok_or(ErrorKind::Null)?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let cart = Cartridge::new(rom)?;
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(Box::into_raw(Box::new(cart))) };
        Ok(())
    })
}

/// Constructs a new cartridge, checking for cartridge integrity.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_new_checked(
    rom: *const u8,
    len: usize,
    out: *mut *mut Cartridge,
) -> Code {
    catch(|| {
        // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
        let rom = unsafe { ptr::slice_from_raw_parts(rom, len).as_ref() }.ok_or(ErrorKind::Null)?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let cart = Cartridge::new_checked(rom)?;
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(Box::into_raw(Box::new(cart))) };
        Ok(())
    })
}

/// Destroys a cartridge instance.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `cart` is not null, it must be a valid cartridge that is never used
///   again.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_free(cart: *mut Cartridge) {
    if !cart.is_null() {
        // SAFETY: `cart` must be a valid cartridge, and never used again.
        drop(unsafe { Box::from_raw(cart) });
    }
}

/// Checks if a cartridge can be constructed from a ROM.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_check(rom: *const u8, len: usize) -> Code {
    catch(|| {
        // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
        let rom = unsafe { ptr::slice_from_raw_parts(rom, len).as_ref() }.ok_or(ErrorKind::Null)?;
        Cartridge::check(rom)?;
        Ok(())
    })
}

/// Gets the cartridge's parsed header.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `cart` is not null, it must be a valid cartridge not in use elsewhere.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_header(cart: *const Cartridge, out: *mut Header) -> Code {
    catch(|| {
        // SAFETY: If not null, `cart` must be a valid cartridge.
        let cart = unsafe { cart.as_ref() }.ok_or(ErrorKind::Null)?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let head = cart.header().into();
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(head) };
        Ok(())
    })
}

/// Flashes data onto the cartridge's RAM.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `cart` is not null, it must be a valid cartridge not in use elsewhere.
/// - If `data` is not null, it must be valid for reads of `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_flash(
    cart: *mut Cartridge,
    data: *const u8,
    len: usize,
) -> Code {
    catch(|| {
        // SAFETY: If not null, `cart` must be a valid cartridge.
        let cart = unsafe { cart.as_mut() }.ok_or(ErrorKind::Null)?;
        // SAFETY: If not null, `data` must be valid for reads of `len` bytes.
        let data =
            unsafe { ptr::slice_from_raw_parts(data, len).as_ref() }.ok_or(ErrorKind::Null)?;
        // Flash data onto RAM
        cart.flash(&mut Cursor::new(data))?;
        Ok(())
    })
}

/// Dumps contents of the cartridge's RAM.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `cart` is not null, it must be a valid cartridge not in use elsewhere.
/// - If `buf` is not null, it must be valid for writes of `*len` bytes.
/// - If `len` is not null, it must be valid for writes, and also for reads if
///   `buf` is not null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_dump(
    cart: *const Cartridge,
    buf: *mut u8,
    len: *mut usize,
) -> Code {
    catch(|| {
        // SAFETY: If not null, `cart` must be a valid cartridge.
        let cart = unsafe { cart.as_ref() }.ok_or(ErrorKind::Null)?;
        let len = NonNull::new(len).ok_or(ErrorKind::Null)?;
        // Dump RAM as data
        let mut ram = Vec::new();
        cart.dump(&mut ram)?;
        // Copy data to buffer
        if !buf.is_null() {
            // SAFETY: `len` must be valid for reads, as `buf` is not null.
            let size = unsafe { len.read() };
            if size < ram.len() {
                return Err(ErrorKind::Buf {
                    found: size,
                    expected: ram.len(),
                });
            }
            // SAFETY: `buf` must be valid for writes of `size` bytes, which
            // fits all of `ram`, and does not overlap it.
            unsafe { buf.copy_from_nonoverlapping(ram.as_ptr(), ram.len()) };
        }
        // SAFETY: `len` is not null, and must be valid for writes.
        unsafe { len.write(ram.len()) };
        Ok(())
    })
}
