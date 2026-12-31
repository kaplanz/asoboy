//! Cartridge header.

use std::ffi::c_char;
use std::ptr::{self, NonNull};

use asoboy::core::cart;
use asoboy::core::cart::head::{self, parts};

use crate::err::{Code, ErrorKind, Result, catch};

/// Mapper hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Mapper {
    None,
    Mbc1,
    Mbc2,
    Mbc3,
    Mbc5,
    Mbc6,
    Mbc7,
    Mmm01,
    M161,
    HuC1,
    HuC3,
    Camera,
}

impl From<&parts::Mapper> for Mapper {
    fn from(mapper: &parts::Mapper) -> Self {
        match mapper {
            parts::Mapper::None { .. } => Self::None,
            parts::Mapper::Mbc1 { .. } => Self::Mbc1,
            parts::Mapper::Mbc2 { .. } => Self::Mbc2,
            parts::Mapper::Mbc3 { .. } => Self::Mbc3,
            parts::Mapper::Mbc5 { .. } => Self::Mbc5,
            parts::Mapper::Mbc6 => Self::Mbc6,
            parts::Mapper::Mbc7 => Self::Mbc7,
            parts::Mapper::Mmm01 { .. } => Self::Mmm01,
            parts::Mapper::M161 => Self::M161,
            parts::Mapper::HuC1 => Self::HuC1,
            parts::Mapper::HuC3 => Self::HuC3,
            parts::Mapper::Camera => Self::Camera,
        }
    }
}

/// Destination code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub enum Region {
    /// Worldwide release.
    World,
    /// Japanese exclusive.
    Japan,
}

impl From<parts::Region> for Region {
    fn from(region: parts::Region) -> Self {
        match region {
            parts::Region::World => Self::World,
            parts::Region::Japan => Self::Japan,
        }
    }
}

/// Cartridge header.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Header {
    /// Game information.
    pub about: About,
    /// Data integrity.
    pub check: Check,
    /// Mapper hardware.
    pub mapper: Mapper,
    /// Additional hardware.
    pub extras: Extras,
    /// Memory hardware.
    pub memory: Memory,
    /// Model compatibility.
    pub compat: Compat,
}

impl From<&cart::Header> for Header {
    fn from(head: &cart::Header) -> Self {
        Self {
            about: (&head.about).into(),
            check: (&head.check).into(),
            mapper: (&head.mapper).into(),
            extras: (&head.mapper).into(),
            memory: (&head.memory).into(),
            compat: (&head.compat).into(),
        }
    }
}

/// Game information.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct About {
    /// Title.
    pub title: [c_char; 17],
    /// Destination code.
    pub region: Region,
    /// Mask ROM version number.
    pub version: u8,
}

impl From<&parts::About> for About {
    fn from(about: &parts::About) -> Self {
        // Copy title, leaving at least one trailing null byte
        let mut title = [0; 17];
        let text = about.title.as_deref().unwrap_or_default();
        for (dst, src) in title[..16].iter_mut().zip(text.bytes()) {
            *dst = src.cast_signed() as c_char;
        }
        Self {
            title,
            region: about.region.into(),
            version: about.version,
        }
    }
}

/// Data integrity.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Check {
    /// Nintendo logo.
    pub logo: bool,
    /// Header checksum.
    pub hchk: u8,
    /// Global checksum.
    pub gchk: u16,
}

impl From<&parts::Check> for Check {
    fn from(&parts::Check { logo, hchk, gchk }: &parts::Check) -> Self {
        Self { logo, hchk, gchk }
    }
}

/// Additional hardware.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Extras {
    /// Whether the cartridge has external RAM.
    pub exram: bool,
    /// Whether the cartridge has a battery.
    pub power: bool,
    /// Whether the cartridge has a real-time clock.
    pub clock: bool,
    /// Whether the cartridge has a rumble motor.
    pub motor: bool,
}

impl From<&parts::Mapper> for Extras {
    #[rustfmt::skip]
    fn from(mapper: &parts::Mapper) -> Self {
        let none = Self::default();
        match *mapper {
            parts::Mapper::None  { exram, power }
          | parts::Mapper::Mbc1  { exram, power }
          | parts::Mapper::Mmm01 { exram, power }        => Self { exram, power, ..none },
            parts::Mapper::Mbc2  { power }               => Self { power, ..none },
            parts::Mapper::Mbc3  { exram, power, clock } => Self { exram, power, clock, ..none },
            parts::Mapper::Mbc5  { exram, power, motor } => Self { exram, power, motor, ..none },
            _                                            => none,
        }
    }
}

/// Memory hardware.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Memory {
    /// ROM size in bytes.
    pub romsz: u32,
    /// RAM size in bytes.
    pub ramsz: u32,
}

impl From<&parts::Memory> for Memory {
    fn from(&parts::Memory { romsz, ramsz }: &parts::Memory) -> Self {
        Self {
            romsz: u32::try_from(romsz).expect("ROM must fit in 32-bit value"),
            ramsz: u32::try_from(ramsz).expect("RAM must fit in 32-bit value"),
        }
    }
}

/// Model compatibility.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct Compat {
    /// DMG flag.
    pub dmg: bool,
    /// CGB flag.
    pub cgb: bool,
    /// SGB flag.
    pub sgb: bool,
}

impl From<&parts::Compat> for Compat {
    fn from(&parts::Compat { dmg, cgb, sgb }: &parts::Compat) -> Self {
        Self { dmg, cgb, sgb }
    }
}

/// Calculates the header checksum.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_hchk(rom: *const u8, len: usize, out: *mut u8) -> Code {
    catch(|| {
        // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
        let rom = unsafe { borrow_rom(rom, len) }?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let chk = head::hchk(rom);
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(chk) };
        Ok(())
    })
}

/// Calculates the global checksum.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes.
/// - If `out` is not null, it must be valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn asoboy_cart_gchk(rom: *const u8, len: usize, out: *mut u16) -> Code {
    catch(|| {
        // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
        let rom = unsafe { borrow_rom(rom, len) }?;
        let out = NonNull::new(out).ok_or(ErrorKind::Null)?;
        let chk = head::gchk(rom);
        // SAFETY: `out` is not null, and must be valid for writes.
        unsafe { out.write(chk) };
        Ok(())
    })
}

/// Borrows a ROM that is long enough to contain a header.
///
/// # Errors
///
/// Returns an error if the pointer is null, or if the ROM is too short.
///
/// # Safety
///
/// Behaviour is undefined if any of the following conditions are violated:
///
/// - If `rom` is not null, it must be valid for reads of `len` bytes for as
///   long as the borrow.
unsafe fn borrow_rom<'a>(rom: *const u8, len: usize) -> Result<&'a [u8]> {
    // SAFETY: If not null, `rom` must be valid for reads of `len` bytes.
    let rom = unsafe { ptr::slice_from_raw_parts(rom, len).as_ref() }.ok_or(ErrorKind::Null)?;
    if rom.len() < 0x150 {
        return Err(cart::Error::from(head::Error::Missing).into());
    }
    Ok(rom)
}
