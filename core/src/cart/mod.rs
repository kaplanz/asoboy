//! Game cartridge.
//!
//! Encoded within the ROM is a [header] describing the physical cartridge
//! hardware upon which the ROM resides.
//!
//! Additionally, one of several supported [memory bank controllers][mbcs] may
//! be used to expand the ROM and external RAM beyond the respective 32 KiB and
//! 8 KiB addressable bytes.
//!
//! [header]: https://gbdev.io/pandocs/The_Cartridge_Header.html
//! [mbcs]:   https://gbdev.io/pandocs/MBCs.html

use std::io;

use asoboy_arch::mem::{self, Memory};
use asoboy_arch::{Block, Shared};

use self::body::Body;
use self::head::parts::Mapper;

pub mod body;
pub mod head;

pub use self::head::Header;

/// Cartridge slot.
///
/// Dispatches accesses to the inserted cartridge, leaving an empty slot
/// unmapped.
#[derive(Clone, Debug, Default)]
pub struct Slot(Shared<Option<Cartridge>>);

impl Slot {
    /// Constructs a new, empty `Slot`.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the inserted cartridge, if any.
    #[must_use]
    pub fn get(&self) -> Option<Cartridge> {
        self.0.borrow().clone()
    }

    /// Inserts a cartridge into the slot.
    pub fn insert(&mut self, cart: Cartridge) {
        *self.0.borrow_mut() = Some(cart);
    }

    /// Ejects the inserted cartridge, if any.
    pub fn eject(&mut self) -> Option<Cartridge> {
        self.0.borrow_mut().take()
    }
}

impl Block for Slot {
    fn reset(&mut self) {
        if let Some(cart) = self.0.borrow_mut().as_mut() {
            cart.reset();
        }
    }
}

impl Memory for Slot {
    fn read(&self, addr: u16) -> mem::Result<u8> {
        self.0
            .borrow()
            .as_ref()
            .map_or(Err(mem::Error::Range), |cart| cart.read(addr))
    }

    fn write(&mut self, addr: u16, data: u8) -> mem::Result<()> {
        self.0
            .borrow_mut()
            .as_mut()
            .map_or(Err(mem::Error::Range), |cart| cart.write(addr, data))
    }
}

/// Game cartridge.
///
/// Contains the ROM and external RAM, along with any mapper hardware.
#[derive(Clone, Debug)]
pub struct Cartridge {
    /// Cartridge header.
    pub(crate) head: Header,
    /// Cartridge body.
    pub(crate) body: Body,
}

impl Cartridge {
    /// Constructs a new `Cartridge`.
    ///
    /// Parses a [`Header`] from the ROM, then initializes the appropriate
    /// memory bank controller.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use [`Cartridge::new_checked`].
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// either be due to invalid header bytes or an unsupported cartridge type.
    pub fn new(rom: &[u8]) -> Result<Self> {
        let head = Header::new(rom)?;
        Ok(Self {
            body: Body::new(&head, rom)?,
            head,
        })
    }

    /// Checks if a cartridge can be constructed from a ROM.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use [`Cartridge::new_checked`].
    ///
    /// # Errors
    ///
    /// Returns an error if the ROM contained invalid header bytes, or if the
    /// cartridge type is unsupported.
    pub fn check(rom: &[u8]) -> Result<()> {
        let head = Header::new(rom)?;
        Body::check(&head, rom)
    }

    /// Constructs a new `Cartridge`, checking for cartridge integrity.
    ///
    /// Parses a [`Header`] from the ROM, then initializes the appropriate
    /// memory bank controller. The checksums in the header must match the ROM.
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// be due to invalid header bytes, a bad checksum, or an unsupported
    /// cartridge type.
    pub fn new_checked(rom: &[u8]) -> Result<Self> {
        let head = Header::new_checked(rom)?;
        Ok(Self {
            body: Body::new(&head, rom)?,
            head,
        })
    }

    /// Constructs a new `Cartridge` without checking the header.
    ///
    /// # Errors
    ///
    /// Returns an error when the cartridge could not be constructed. This will
    /// either be due to missing header bytes or an unsupported cartridge type.
    pub fn new_unchecked(rom: &[u8]) -> Result<Self> {
        let head = Header::new_unchecked(rom)?;
        Ok(Self {
            body: Body::new(&head, rom)?,
            head,
        })
    }

    /// Reads the cartridge's title from the header.
    ///
    /// # Note
    ///
    /// If the header's title field is either unspecified or invalid, a
    /// placeholder of "Unknown" is used instead.
    #[must_use]
    pub fn title(&self) -> &str {
        self.head.about.title.as_deref().unwrap_or("Unknown")
    }

    /// Gets the cartridge's parsed header.
    #[must_use]
    pub fn header(&self) -> &Header {
        &self.head
    }

    /// Flashes data onto the cartridge's RAM.
    ///
    /// # Errors
    ///
    /// May generate an I/O error indicating that the operation could not be
    /// completed. If an error is returned then the RAM is unchanged.
    pub fn flash(&mut self, buf: &mut impl io::Read) -> io::Result<usize> {
        self.body.flash(buf)
    }

    /// Dumps contents of the cartridge's RAM.
    ///
    /// # Errors
    ///
    /// May generate an I/O error indicating that the operation could not be
    /// completed. If an error is returned then some bytes may have been
    /// written.
    pub fn dump(&self, buf: &mut impl io::Write) -> io::Result<usize> {
        self.body.dump(buf)
    }
}

impl Block for Cartridge {
    fn reset(&mut self) {
        self.body.reset();
    }
}

impl Memory for Cartridge {
    fn read(&self, addr: u16) -> mem::Result<u8> {
        self.body.read(addr)
    }

    fn write(&mut self, addr: u16, data: u8) -> mem::Result<()> {
        self.body.write(addr, data)
    }
}

/// A convenient type alias for [`Result`](std::result::Result).
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// An error caused by constructing a [cartridge](Cartridge).
#[derive(Debug)]
#[derive(thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Bad cartridge header.
    #[error("bad cartridge header")]
    Header(#[from] head::Error),
    /// Unsupported cartridge type.
    #[error("unsupported cartridge: {0}")]
    Unsupported(Mapper),
}

#[cfg(test)]
mod tests;
