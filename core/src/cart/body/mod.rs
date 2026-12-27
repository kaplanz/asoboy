//! Memory bank controllers.
//!
//! Implementations of various kinds of cartridge hardware.

#![allow(clippy::module_name_repetitions)]

use std::fmt::Debug;
use std::io::{self, Read};

use asoboy_arch::mem::{self, Memory};
use asoboy_arch::{Block, Shared};
use log::{debug, trace};

use super::{Error, Header, Mapper, Result};

mod mbc1;
mod mbc2;
mod mbc3;
mod mbc5;
mod none;

pub use self::mbc1::Mbc1;
pub use self::mbc2::Mbc2;
pub use self::mbc3::Mbc3;
pub use self::mbc5::Mbc5;
pub use self::none::None;

/// Memory data.
type Data = Box<[u8]>;

/// Memory device.
type Device = Shared<dyn Memory>;

/// Memory bank controller.
pub trait Mbc {
    /// Gets the contents of the cartridge's ROM.
    fn rom(&self) -> Device;

    /// Gets the contents of the cartridge's RAM.
    fn ram(&self) -> Device;
}

/// Cartridge body.
///
/// Contains the cartridge's ROM and RAM, modelling cartridge-specific hardware.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub(crate) enum Body {
    None(None),
    Mbc1(Mbc1),
    Mbc2(Mbc2),
    Mbc3(Mbc3),
    Mbc5(Mbc5),
}

impl Body {
    /// Constructs a new `Body`.
    ///
    /// # Errors
    ///
    /// Returns an error if unsupported cartridge type is specified in the
    /// header.
    pub fn new(head: &Header, rom: &[u8]) -> Result<Self> {
        // Initialize ROM
        let rom = init::rom(head, rom);
        if !rom.is_empty() {
            trace!("cart ROM:\n{}", hexd::Printer::<u8>::new(0, &rom));
        }
        // Initialize RAM
        let ram = init::ram(head);
        // Construct body
        match &head.mapper {
            &Mapper::None { .. } => Ok(Body::None(None::new(rom, ram))),
            &Mapper::Mbc1 { .. } => Ok(Body::Mbc1(Mbc1::new(rom, ram))),
            &Mapper::Mbc2 { .. } => Ok(Body::Mbc2(Mbc2::new(rom, ram))),
            &Mapper::Mbc3 { .. } => Ok(Body::Mbc3(Mbc3::new(rom, ram))),
            &Mapper::Mbc5 { .. } => Ok(Body::Mbc5(Mbc5::new(rom, ram))),
            kind => Err(Error::Unsupported(kind.clone())),
        }
    }

    /// Checks if a body can be constructed from a ROM.
    ///
    /// # Errors
    ///
    /// Returns an error if unsupported cartridge type is specified in the
    /// header.
    #[expect(unused_variables)]
    pub fn check(head: &Header, rom: &[u8]) -> Result<()> {
        match &head.mapper {
            Mapper::None { .. }
            | Mapper::Mbc1 { .. }
            | Mapper::Mbc2 { .. }
            | Mapper::Mbc3 { .. }
            | Mapper::Mbc5 { .. } => Ok(()),
            kind => Err(Error::Unsupported(kind.clone())),
        }
    }
}

impl Block for Body {
    fn ready(&self) -> bool {
        match self {
            Body::None(mbc) => mbc.ready(),
            Body::Mbc1(mbc) => mbc.ready(),
            Body::Mbc2(mbc) => mbc.ready(),
            Body::Mbc3(mbc) => mbc.ready(),
            Body::Mbc5(mbc) => mbc.ready(),
        }
    }

    fn cycle(&mut self) {
        match self {
            Body::None(mbc) => mbc.cycle(),
            Body::Mbc1(mbc) => mbc.cycle(),
            Body::Mbc2(mbc) => mbc.cycle(),
            Body::Mbc3(mbc) => mbc.cycle(),
            Body::Mbc5(mbc) => mbc.cycle(),
        }
    }

    fn reset(&mut self) {
        match self {
            Body::None(mbc) => mbc.reset(),
            Body::Mbc1(mbc) => mbc.reset(),
            Body::Mbc2(mbc) => mbc.reset(),
            Body::Mbc3(mbc) => mbc.reset(),
            Body::Mbc5(mbc) => mbc.reset(),
        }
    }
}

impl Mbc for Body {
    fn rom(&self) -> Device {
        match self {
            Body::None(mbc) => mbc.rom(),
            Body::Mbc1(mbc) => mbc.rom(),
            Body::Mbc2(mbc) => mbc.rom(),
            Body::Mbc3(mbc) => mbc.rom(),
            Body::Mbc5(mbc) => mbc.rom(),
        }
    }

    fn ram(&self) -> Device {
        match self {
            Body::None(mbc) => mbc.ram(),
            Body::Mbc1(mbc) => mbc.ram(),
            Body::Mbc2(mbc) => mbc.ram(),
            Body::Mbc3(mbc) => mbc.ram(),
            Body::Mbc5(mbc) => mbc.ram(),
        }
    }
}

impl Memory for Body {
    fn read(&self, addr: u16) -> mem::Result<u8> {
        match addr {
            // Cartridge ROM
            0x0000..=0x7fff => match self {
                Body::None(mbc) => mbc.rom.read(addr),
                Body::Mbc1(mbc) => mbc.rom.read(addr),
                Body::Mbc2(mbc) => mbc.rom.read(addr),
                Body::Mbc3(mbc) => mbc.rom.read(addr),
                Body::Mbc5(mbc) => mbc.rom.read(addr),
            },
            // Cartridge RAM
            0xa000..=0xbfff => {
                let addr = addr & 0x1fff;
                match self {
                    Body::None(mbc) => mbc.ram.read(addr),
                    Body::Mbc1(mbc) => mbc.ram.read(addr),
                    Body::Mbc2(mbc) => mbc.ram.read(addr),
                    Body::Mbc3(mbc) => mbc.ram.read(addr),
                    Body::Mbc5(mbc) => mbc.ram.read(addr),
                }
            }
            _ => Err(mem::Error::Range),
        }
    }

    fn write(&mut self, addr: u16, data: u8) -> mem::Result<()> {
        match addr {
            // Cartridge ROM
            0x0000..=0x7fff => match self {
                Body::None(mbc) => mbc.rom.write(addr, data),
                Body::Mbc1(mbc) => mbc.rom.write(addr, data),
                Body::Mbc2(mbc) => mbc.rom.write(addr, data),
                Body::Mbc3(mbc) => mbc.rom.write(addr, data),
                Body::Mbc5(mbc) => mbc.rom.write(addr, data),
            },
            // Cartridge RAM
            0xa000..=0xbfff => {
                let addr = addr & 0x1fff;
                match self {
                    Body::None(mbc) => mbc.ram.write(addr, data),
                    Body::Mbc1(mbc) => mbc.ram.write(addr, data),
                    Body::Mbc2(mbc) => mbc.ram.write(addr, data),
                    Body::Mbc3(mbc) => mbc.ram.write(addr, data),
                    Body::Mbc5(mbc) => mbc.ram.write(addr, data),
                }
            }
            _ => Err(mem::Error::Range),
        }
    }
}

impl Body {
    /// Flashes data onto the cartridge's RAM.
    ///
    /// # Errors
    ///
    /// May generate an I/O error indicating that the operation could not be
    /// completed. If an error is returned then the RAM is unchanged.
    pub fn flash(&mut self, buf: &mut impl io::Read) -> io::Result<usize> {
        let mut flash = |ram: &mut [u8]| {
            // Read into temporary buffer
            let mut data = Vec::with_capacity(ram.len());
            let read = buf.take(ram.len() as u64).read_to_end(&mut data);
            // Copy into cartridge RAM
            read.inspect(|&nbytes| {
                ram[..nbytes].copy_from_slice(&data);
                debug!("loaded {size}", size = bfmt::Size::from(nbytes));
                trace!("cart RAM:\n{}", hexd::Printer::<u8>::new(0, ram));
            })
        };
        match self {
            Body::None(mbc) => flash(mbc.ram.borrow_mut().inner_mut()),
            Body::Mbc1(mbc) => flash(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc2(mbc) => flash(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc3(mbc) => flash(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc5(mbc) => flash(mbc.ram.borrow_mut().mem.as_mut()),
        }
    }

    /// Dumps contents of the cartridge's RAM.
    ///
    /// # Errors
    ///
    /// May generate an I/O error indicating that the operation could not be
    /// completed. If an error is returned then some bytes may have been
    /// written.
    pub fn dump(&self, buf: &mut impl io::Write) -> io::Result<usize> {
        let mut dump = |ram: &[u8]| {
            buf.write_all(ram).map(|()| ram.len()).inspect(|&nbytes| {
                debug!("dumped {size}", size = bfmt::Size::from(nbytes));
                trace!("cart RAM:\n{}", hexd::Printer::<u8>::new(0, ram));
            })
        };
        match self {
            Body::None(mbc) => dump(mbc.ram.borrow_mut().inner_mut()),
            Body::Mbc1(mbc) => dump(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc2(mbc) => dump(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc3(mbc) => dump(mbc.ram.borrow_mut().mem.as_mut()),
            Body::Mbc5(mbc) => dump(mbc.ram.borrow_mut().mem.as_mut()),
        }
    }
}

mod init {
    use std::cmp::Ordering;
    use std::iter;

    use log::{debug, warn};

    use super::{Data, Header, Mapper};

    /// Constructs a new ROM.
    pub fn rom(head: &Header, rom: &[u8]) -> Data {
        let read = rom.len();
        match read.cmp(&head.memory.romsz) {
            Ordering::Less => {
                warn!(
                    "loaded {init}; remaining {diff} uninitialized",
                    init = bfmt::Size::from(read),
                    diff = bfmt::Size::from(head.memory.romsz - read),
                );
            }
            Ordering::Equal => debug!("loaded {read}", read = bfmt::Size::from(read)),
            Ordering::Greater => {
                warn!(
                    "loaded {init}; remaining {diff} truncated",
                    init = bfmt::Size::from(head.memory.romsz),
                    diff = bfmt::Size::from(read - head.memory.romsz),
                );
            }
        }
        rom.iter()
            .copied()
            // pad missing values with open bus value
            .chain(iter::repeat(0xff))
            // truncate based on recorded cartridge size
            .take(head.memory.romsz)
            // collect as a heap-allocated slice
            .collect::<Box<_>>()
    }

    /// Constructs a new RAM.
    pub fn ram(head: &Header) -> Data {
        // NOTE: MBC2 contains 512 half-bytes of built-in RAM, which is not
        //       reported by the header.
        if let Mapper::Mbc2 { .. } = head.mapper {
            return vec![0; 0x200].into_boxed_slice();
        }
        if head.mapper.has_ram() && head.memory.ramsz == 0 {
            warn!("cartridge supports RAM, but specified size is zero");
        }
        if !head.mapper.has_ram() && head.memory.ramsz > 0 {
            warn!(
                "cartridge does not support RAM, but specified size is non-zero (found: {})",
                head.memory.ramsz
            );
        }
        vec![0; head.memory.ramsz].into_boxed_slice()
    }
}
