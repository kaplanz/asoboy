//
//  GameBoy.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI
import Foundation

/// Emulator instance.
///
/// Use ``insert(_:)`` to insert a cartridge, and ``cycle()`` to emulate a
/// single cycle.
public final class GameBoy {
    /// Clock frequency.
    ///
    /// Crystal oscillator frequency of 4 MiHz, in Hz.
    public static let clock: UInt32 = ASOBOY_CLOCK

    /// Underlying instance.
    let ptr: OpaquePointer

    /// Constructs a new emulator.
    ///
    /// The bootup sequence is simulated. This prepares the emulator to run the
    /// contents of a game cartridge.
    ///
    /// New instances behave deterministically, starting from the same state as
    /// after a hard reset. Use ``reset()`` for a soft reset.
    public init() {
        var out: OpaquePointer?
        AsoboyError.assert(asoboy_new(nil, 0, &out))
        ptr = out!
    }

    /// Constructs a new emulator, initialized with the provided boot ROM.
    ///
    /// New instances behave deterministically, starting from the same state as
    /// after a hard reset. Use ``reset()`` for a soft reset.
    ///
    /// - Parameter boot: Boot ROM data.
    /// - Throws: An error if the boot ROM is not 256 bytes long.
    public init(boot: Data) throws(AsoboyError) {
        var out: OpaquePointer?
        try AsoboyError.check(asoboy_new([UInt8](boot), boot.count, &out))
        ptr = out!
    }

    deinit {
        asoboy_free(ptr)
    }

    /// Performs a soft reset.
    ///
    /// Analogous to a reset on real hardware without toggling power. Only some
    /// hardware registers are reset, and memory is typically left in its
    /// previous state, which can affect games that depend on it. Any pressed
    /// buttons are released.
    ///
    /// To perform a hard reset, construct a new emulator.
    public func reset() {
        AsoboyError.assert(asoboy_reset(ptr))
    }

    /// Emulates a single cycle.
    ///
    /// A single cycle refers to the smallest period of time modelled by the
    /// emulator. This is one quarter of a machine cycle, also referred to as a
    /// T-cycle.
    ///
    /// To accurately synchronize emulated time to wall clock time, this
    /// function should be called ``clock`` times per second.
    public func cycle() {
        AsoboyError.assert(asoboy_cycle(ptr))
    }
}

extension GameBoy {
    /// Inserts a game cartridge.
    ///
    /// If a cartridge is already inserted, it will first be ejected and
    /// destroyed.
    ///
    /// - Parameter cart: Cartridge to insert.
    public func insert(_ cart: consuming Cartridge) {
        AsoboyError.assert(asoboy_insert(ptr, cart.take()))
    }

    /// Ejects the inserted game cartridge, if any.
    ///
    /// - Returns: Ejected cartridge, or `nil` if none was inserted.
    @discardableResult
    public func eject() -> Cartridge? {
        var out: OpaquePointer?
        AsoboyError.assert(asoboy_eject(ptr, &out))
        guard let out else { return nil }
        return .init(out)
    }
}
