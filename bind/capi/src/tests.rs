use std::cell::Cell;
use std::ffi::{c_char, c_int, c_void};
use std::mem::{MaybeUninit, offset_of};
use std::{ptr, slice, thread};

use asoboy::api::audio::Audio;
use asoboy::api::video::Video;
use asoboy::arch::Block;
use asoboy::core::cart::Cartridge;
use asoboy::core::dmg::GameBoy;

use crate::cart::head::{Header, Mapper, Region, asoboy_cart_gchk, asoboy_cart_hchk};
use crate::cart::{
    asoboy_cart_dump,
    asoboy_cart_flash,
    asoboy_cart_free,
    asoboy_cart_header,
    asoboy_cart_new,
};
use crate::emu::audio::{Sample, asoboy_sample};
use crate::emu::input::{asoboy_press, asoboy_release};
use crate::emu::video::{asoboy_frame, asoboy_vsync};
use crate::emu::{
    asoboy_cart,
    asoboy_cycle,
    asoboy_eject,
    asoboy_free,
    asoboy_insert,
    asoboy_new,
    asoboy_reset,
};
use crate::err::{Code, asoboy_error_last, asoboy_error_source, catch};
use crate::log::{asoboy_log_init, asoboy_log_set_level};

/// Game with a battery and external RAM.
const ROM: &[u8] = include_bytes!("../../../roms/games/porklike/porklike.gb");

/// Constructs a new cartridge.
fn cart(rom: &[u8]) -> *mut Cartridge {
    let mut out = ptr::null_mut();
    let code = unsafe { asoboy_cart_new(rom.as_ptr(), rom.len(), &raw mut out) };
    assert_eq!(code, Code::Ok);
    out
}

/// Constructs a new Game Boy.
fn emu() -> *mut GameBoy {
    let mut out = ptr::null_mut();
    let code = unsafe { asoboy_new(ptr::null(), 0, &raw mut out) };
    assert_eq!(code, Code::Ok);
    out
}

#[test]
fn error_last_works() {
    thread::spawn(|| {
        // Null until a function has failed
        unsafe { asoboy_free(emu()) };
        assert!(asoboy_error_last().is_null());
        assert_eq!(unsafe { asoboy_reset(ptr::null_mut()) }, Code::Err);
        let err = asoboy_error_last();
        assert!(!err.is_null());
        // Kept on success
        unsafe { asoboy_free(emu()) };
        assert_eq!(asoboy_error_last(), err);
        // Separate for each thread
        thread::spawn(|| assert!(asoboy_error_last().is_null()))
            .join()
            .unwrap();
    })
    .join()
    .unwrap();
}

#[test]
fn catch_works() {
    assert_eq!(catch(|| panic!()), Code::Err);
    // Caused by the panic
    let err = unsafe { asoboy_error_source(asoboy_error_last()) };
    assert!(!err.is_null());
    assert!(unsafe { asoboy_error_source(err) }.is_null());
}

#[test]
fn layout_works() {
    assert_eq!((size_of::<Code>(), size_of::<Mapper>()), (4, 4));
    assert_eq!(size_of::<Region>(), 4);
    // Check header groups
    assert_eq!(size_of::<Header>(), 52);
    assert_eq!(offset_of!(Header, about), 0);
    assert_eq!(offset_of!(Header, check), 28);
    assert_eq!(offset_of!(Header, mapper), 32);
    assert_eq!(offset_of!(Header, extras), 36);
    assert_eq!(offset_of!(Header, memory), 40);
    assert_eq!(offset_of!(Header, compat), 48);
    // Check header fields
    assert_eq!(offset_of!(Header, about.title), 0);
    assert_eq!(offset_of!(Header, about.region), 20);
    assert_eq!(offset_of!(Header, about.version), 24);
    assert_eq!(offset_of!(Header, check.logo), 28);
    assert_eq!(offset_of!(Header, check.hchk), 29);
    assert_eq!(offset_of!(Header, check.gchk), 30);
    assert_eq!(offset_of!(Header, extras.exram), 36);
    assert_eq!(offset_of!(Header, extras.power), 37);
    assert_eq!(offset_of!(Header, extras.clock), 38);
    assert_eq!(offset_of!(Header, extras.motor), 39);
    assert_eq!(offset_of!(Header, memory.romsz), 40);
    assert_eq!(offset_of!(Header, memory.ramsz), 44);
    assert_eq!(offset_of!(Header, compat.dmg), 48);
    assert_eq!(offset_of!(Header, compat.cgb), 49);
    assert_eq!(offset_of!(Header, compat.sgb), 50);
    // Check audio sample
    assert_eq!(size_of::<Sample>(), 8);
    assert_eq!(offset_of!(Sample, lt), 0);
    assert_eq!(offset_of!(Sample, rt), 4);
}

#[test]
fn log_works() {
    thread_local! {
        /// Messages logged by this thread.
        static COUNT: Cell<usize> = const { Cell::new(0) };
    }

    unsafe extern "C" fn count(
        ctx: *mut c_void,
        _level: c_int,
        _scope: *const c_char,
        _msg: *const c_char,
    ) {
        assert_eq!(ctx, ptr::dangling_mut());
        COUNT.set(COUNT.get() + 1);
    }

    // Disabled by default
    let code = unsafe { asoboy_log_init(Some(count), ptr::dangling_mut()) };
    assert_eq!(code, Code::Ok);
    ::log::error!("");
    assert_eq!(COUNT.get(), 0);
    // Limited by level
    asoboy_log_set_level(2);
    ::log::warn!("");
    ::log::info!("");
    assert_eq!(COUNT.get(), 1);
    // Clamped to range
    asoboy_log_set_level(99);
    ::log::trace!("");
    assert_eq!(COUNT.get(), 2);
    asoboy_log_set_level(-1);
    ::log::error!("");
    assert_eq!(COUNT.get(), 2);
    // Only set once
    let code = unsafe { asoboy_log_init(Some(count), ptr::dangling_mut()) };
    assert_eq!(code, Code::Err);
}

#[test]
fn cart_works() {
    let cart = cart(ROM);
    let mut head = MaybeUninit::uninit();
    let code = unsafe { asoboy_cart_header(cart, head.as_mut_ptr()) };
    assert_eq!(code, Code::Ok);
    let head = unsafe { head.assume_init() };
    let want = Cartridge::new(ROM).unwrap();
    assert_eq!(head, Header::from(want.header()));

    // Calculate checksums
    let (mut hchk, mut gchk) = (0, 0);
    let (rom, len) = (ROM.as_ptr(), ROM.len());
    let code = unsafe { asoboy_cart_hchk(rom, len, &raw mut hchk) };
    assert_eq!((code, hchk), (Code::Ok, head.check.hchk));
    let code = unsafe { asoboy_cart_gchk(rom, len, &raw mut gchk) };
    assert_eq!((code, gchk), (Code::Ok, head.check.gchk));

    // Get size of RAM
    let mut size = MaybeUninit::uninit();
    let code = unsafe { asoboy_cart_dump(cart, ptr::null_mut(), size.as_mut_ptr()) };
    assert_eq!(code, Code::Ok);
    let size = unsafe { size.assume_init() };
    assert_eq!(size, head.memory.ramsz as usize);

    // Flash and dump RAM
    let save = vec![0x5a; size + 1];
    let mut dump = vec![0; size];
    let code = unsafe { asoboy_cart_flash(cart, save.as_ptr(), save.len()) };
    assert_eq!(code, Code::Ok);
    let mut len = size - 1;
    let code = unsafe { asoboy_cart_dump(cart, dump.as_mut_ptr(), &raw mut len) };
    assert_eq!(code, Code::Err);
    assert_eq!((len, &dump), (size - 1, &vec![0; size]));
    len = size + 1;
    let code = unsafe { asoboy_cart_dump(cart, dump.as_mut_ptr(), &raw mut len) };
    assert_eq!((code, len), (Code::Ok, size));
    assert_eq!(dump, save[..size]);

    unsafe { asoboy_cart_free(cart) };
    unsafe { asoboy_cart_free(ptr::null_mut()) };
}

#[test]
fn emu_works() {
    let emu = emu();
    // Run without a cartridge
    assert_eq!(unsafe { asoboy_cycle(emu) }, Code::Ok);

    // Eject without a cartridge
    let mut out = ptr::dangling_mut();
    assert_eq!(unsafe { asoboy_eject(emu, &raw mut out) }, Code::Ok);
    assert!(out.is_null());

    // Insert and eject a cartridge
    assert_eq!(unsafe { asoboy_insert(emu, cart(ROM)) }, Code::Ok);
    assert_eq!(unsafe { asoboy_insert(emu, cart(ROM)) }, Code::Ok);
    assert_eq!(unsafe { asoboy_press(emu, 3) }, Code::Ok);
    assert_eq!(unsafe { asoboy_release(emu, 3) }, Code::Ok);
    assert_eq!(unsafe { asoboy_reset(emu) }, Code::Ok);
    assert_eq!(unsafe { asoboy_eject(emu, &raw mut out) }, Code::Ok);
    assert!(!out.is_null());

    unsafe { asoboy_cart_free(out) };
    unsafe { asoboy_free(emu) };
    unsafe { asoboy_free(ptr::null_mut()) };
}

#[test]
fn emu_cart_works() {
    let emu = emu();
    // Null without a cartridge
    let mut out = ptr::dangling_mut();
    assert_eq!(unsafe { asoboy_cart(emu, &raw mut out) }, Code::Ok);
    assert!(out.is_null());

    // Shares memory with the inserted cartridge
    assert_eq!(unsafe { asoboy_insert(emu, cart(ROM)) }, Code::Ok);
    assert_eq!(unsafe { asoboy_cart(emu, &raw mut out) }, Code::Ok);
    let code = unsafe { asoboy_cart_flash(out, [1, 2].as_ptr(), 2) };
    assert_eq!(code, Code::Ok);
    unsafe { asoboy_cart_free(out) };

    // Still inserted once destroyed
    assert_eq!(unsafe { asoboy_eject(emu, &raw mut out) }, Code::Ok);
    let mut dump = vec![0; 0x2000];
    let mut len = dump.len();
    let code = unsafe { asoboy_cart_dump(out, dump.as_mut_ptr(), &raw mut len) };
    assert_eq!(code, Code::Ok);
    assert_eq!(dump[..2], [1, 2]);

    unsafe { asoboy_cart_free(out) };
    unsafe { asoboy_free(emu) };
}

#[test]
fn button_works() {
    // Create a game that saves the joypad state to RAM
    let mut rom = ROM.to_vec();
    rom[0x100..0x103].copy_from_slice(&[0xc3, 0x50, 0x01]); // jp $0150
    rom[0x150..0x169].copy_from_slice(&[
        0x3e, 0x0a, 0xea, 0x00, 0x00, // enable RAM
        0x3e, 0x10, 0xe0, 0x00, 0xf0, 0x00, 0xea, 0x00, 0xa0, // save buttons
        0x3e, 0x20, 0xe0, 0x00, 0xf0, 0x00, 0xea, 0x01, 0xa0, // save d-pad
        0x18, 0xec, // repeat
    ]);
    let emu = emu();
    assert_eq!(unsafe { asoboy_insert(emu, cart(&rom)) }, Code::Ok);
    let mut cart = ptr::null_mut();
    assert_eq!(unsafe { asoboy_cart(emu, &raw mut cart) }, Code::Ok);

    // Press each button on its own
    for button in 0..8 {
        assert_eq!(unsafe { asoboy_press(emu, button) }, Code::Ok);
        for _ in 0..1000 {
            assert_eq!(unsafe { asoboy_cycle(emu) }, Code::Ok);
        }
        assert_eq!(unsafe { asoboy_release(emu, button) }, Code::Ok);
        // Pressed buttons read as zero
        let mut dump = [0; 0x2000];
        let mut len = dump.len();
        let code = unsafe { asoboy_cart_dump(cart, dump.as_mut_ptr(), &raw mut len) };
        assert_eq!(code, Code::Ok);
        assert_eq!(dump[1] << 4 | dump[0] & 0x0f, !(1 << button));
    }
    // Reject invalid buttons
    assert_eq!(unsafe { asoboy_press(emu, -1) }, Code::Err);
    assert_eq!(unsafe { asoboy_press(emu, 8) }, Code::Err);

    unsafe { asoboy_cart_free(cart) };
    unsafe { asoboy_free(emu) };
}

#[test]
fn cycle_matches() {
    // Create both emulators
    let emu = emu();
    assert_eq!(unsafe { asoboy_insert(emu, cart(ROM)) }, Code::Ok);
    let mut dmg: GameBoy = GameBoy::new();
    dmg.insert(Cartridge::new(ROM).unwrap());

    let mut frames = 0;
    while frames < 120 {
        assert_eq!(unsafe { asoboy_cycle(emu) }, Code::Ok);
        dmg.cycle();
        // Compare audio
        let want = Sample::from(dmg.sample().mix());
        assert_eq!(unsafe { asoboy_sample(emu) }, want);
        // Compare video
        assert_eq!(unsafe { asoboy_vsync(emu) }, dmg.vsync());
        if dmg.vsync() {
            let frame = unsafe { slice::from_raw_parts(asoboy_frame(emu), 160 * 144) };
            assert!(
                dmg.frame()
                    .iter()
                    .map(|&pix| pix as u8)
                    .eq(frame.iter().copied())
            );
            frames += 1;
        }
    }
    unsafe { asoboy_free(emu) };
}
