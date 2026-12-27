use super::*;

/// Sample cart ROM.
const GAME: &[u8; 0x8000] = include_bytes!("../../../roms/games/2048/2048.gb");

/// Stream transferring a single byte at a time.
#[derive(Default)]
struct Trickle {
    /// Transferred data.
    buf: Vec<u8>,
    /// Remaining capacity.
    cap: usize,
}

impl io::Read for Trickle {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.cap == 0 {
            return Err(io::ErrorKind::Other.into());
        }
        let Some(byte) = buf.first_mut() else {
            return Ok(0);
        };
        *byte = 0xaa;
        self.cap -= 1;
        Ok(1)
    }
}

impl io::Write for Trickle {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let len = buf.len().min(self.cap).min(1);
        self.buf.extend(&buf[..len]);
        self.cap -= len;
        Ok(len)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn dump(cart: &Cartridge) -> Vec<u8> {
    let mut buf = Vec::new();
    cart.dump(&mut buf).unwrap();
    buf
}

#[test]
fn flash_partial_works() {
    let mut cart = Cartridge::new(GAME).unwrap();
    let size = dump(&cart).len();
    let mut file = Trickle {
        cap: size,
        ..Default::default()
    };
    assert_eq!(cart.flash(&mut file).unwrap(), size);
    assert_eq!(dump(&cart), vec![0xaa; size]);
}

#[test]
fn flash_error_works() {
    let mut cart = Cartridge::new(GAME).unwrap();
    let data = dump(&cart);
    let mut file = Trickle {
        cap: data.len() / 2,
        ..Default::default()
    };
    assert!(cart.flash(&mut file).is_err());
    assert_eq!(dump(&cart), data);
}

#[test]
fn dump_partial_works() {
    let mut cart = Cartridge::new(GAME).unwrap();
    let size = dump(&cart).len();
    cart.flash(&mut io::repeat(0xaa)).unwrap();
    let mut file = Trickle {
        cap: size,
        ..Default::default()
    };
    assert_eq!(cart.dump(&mut file).unwrap(), size);
    assert_eq!(file.buf, vec![0xaa; size]);
}

#[test]
fn dump_error_works() {
    let cart = Cartridge::new(GAME).unwrap();
    let mut file = Trickle {
        cap: dump(&cart).len() / 2,
        ..Default::default()
    };
    assert!(cart.dump(&mut file).is_err());
}
