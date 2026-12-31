//! Joypad controller.

use std::collections::HashSet;
use std::ops::BitOr;

use asoboy_arch::mem::Memory;
use asoboy_arch::reg::Register;
use asoboy_arch::{Block, Shared};
use log::{debug, trace};

use super::irq::{self, Interrupt};
use crate::api::input::{Event, Input as Api, State};

/// Joypad inputs.
///
/// Represents the 4 face buttons and directional inputs on the joypad.
#[rustfmt::skip]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(rename_all = "lowercase")
)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Button {
    /// Game button: A
    A      = 0b0010_0001,
    /// Game button: B
    B      = 0b0010_0010,
    /// Menu button: Select
    Select = 0b0010_0100,
    /// Menu button: Start
    Start  = 0b0010_1000,
    /// D-pad input: Right
    Right  = 0b0001_0001,
    /// D-pad input: Left
    Left   = 0b0001_0010,
    /// D-pad input: Up
    Up     = 0b0001_0100,
    /// D-pad input: Down
    Down   = 0b0001_1000,
}

impl Button {
    fn mode(self) -> u8 {
        Mode::MASK & self as u8
    }

    fn key(self) -> u8 {
        Mode::KEYS & self as u8
    }
}

impl crate::api::input::Button for Button {}

/// Joypad register mode.
#[derive(Copy, Clone, Debug, Default)]
pub enum Mode {
    /// Select none.
    #[default]
    None = 0b0000_0000,
    /// Select d-pad.
    DPad = 0b0001_1111,
    /// Select button.
    Keys = 0b0010_1111,
    /// Select both.
    Both = 0b0011_1111,
}

impl Mode {
    const KEYS: u8 = 0b0000_1111;
    const MASK: u8 = 0b0011_0000;

    fn mode(self) -> u8 {
        Self::MASK & self as u8
    }

    fn select(self, btn: Button) -> bool {
        btn.mode() & self.mode() != 0
    }
}

/// Joypad controller.
#[derive(Debug)]
pub struct Joypad {
    /// Joypad register.
    pub reg: Shared<Control>,
    /// Interrupt line.
    pub irq: irq::Line,
}

impl Api for Joypad {
    type Button = Button;

    fn recv(&mut self, events: impl IntoIterator<Item = Event<Self::Button>>) {
        // Borrow controller state
        let mut con = self.reg.borrow_mut();
        // Update pressed keys
        let mut updated = false;
        for Event { input: btn, state } in events {
            trace!("event: {btn:?}, {state:?}");
            // Update internal state
            let last = con.pressed();
            updated |= match state {
                State::Dn => con.keys.insert(btn),
                State::Up => con.keys.remove(&btn),
            };
            // Request an interrupt on the first press
            con.int |= !last && con.pressed();
        }
        // Handle key updates
        if updated {
            debug!("updated keys: {:?}", con.keys);
        } else {
            trace!("received no input events");
        }
    }
}

impl Block for Joypad {
    fn ready(&self) -> bool {
        self.reg.borrow().int
    }

    fn cycle(&mut self) {
        // Forward the requested interrupt
        self.reg.borrow_mut().int = false;
        self.irq.raise(Interrupt::Joypad);
    }

    fn reset(&mut self) {
        self.reg.reset();
    }
}

/// Joypad register.
#[derive(Debug, Default)]
pub struct Control {
    /// Selected buttons.
    mode: Mode,
    /// Pressed buttons.
    keys: HashSet<Button>,
    /// Interrupt request.
    int: bool,
}

impl Control {
    /// Checks if any selected button is pressed.
    fn pressed(&self) -> bool {
        self.keys.iter().any(|btn| self.mode.select(*btn))
    }
}

impl Block for Control {
    fn reset(&mut self) {
        std::mem::take(self);
    }
}

impl Memory for Control {
    fn read(&self, _: u16) -> asoboy_arch::mem::Result<u8> {
        Ok(self.load())
    }

    fn write(&mut self, _: u16, data: u8) -> asoboy_arch::mem::Result<()> {
        self.store(data);
        Ok(())
    }
}

impl Register for Control {
    type Value = u8;

    fn load(&self) -> Self::Value {
        !self
            .keys
            .iter()
            .copied()
            // keep only selected keys
            .filter(|btn| self.mode.select(*btn))
            // mask the button's key
            .map(Button::key)
            // apply selected mode
            .fold(self.mode.mode(), BitOr::bitor)
    }

    fn store(&mut self, value: Self::Value) {
        let joyp = reg::P1::from_bits(!value);
        let last = self.pressed();
        self.mode = match (joyp.action(), joyp.direction()) {
            (false, false) => Mode::None,
            (false, true) => Mode::DPad,
            (true, false) => Mode::Keys,
            (true, true) => Mode::Both,
        };
        // Request an interrupt if a held button is selected
        self.int |= !last && self.pressed();
    }
}

pub mod reg;
