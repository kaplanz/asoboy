//
//  Cartridge.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI
import Foundation

/// Game cartridge.
///
/// Contains the ROM and external RAM, along with any mapper hardware. Use
/// ``GameBoy/insert(_:)`` to insert the cartridge into an emulator.
public struct Cartridge: ~Copyable, Sendable {
    /// Underlying instance, which has no other owner.
    nonisolated(unsafe) let ptr: OpaquePointer

    /// Takes ownership of an instance.
    init(_ ptr: OpaquePointer) {
        self.ptr = ptr
    }

    /// Constructs a new cartridge.
    ///
    /// Parses the header from the ROM, then initializes the appropriate memory
    /// bank controller.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use ``init(checked:)``.
    ///
    /// - Parameter rom: ROM data.
    /// - Throws: An error when the cartridge could not be constructed. This
    ///   will either be due to invalid header bytes or an unsupported cartridge
    ///   type.
    public init(rom: Data) throws(AsoboyError) {
        var out: OpaquePointer?
        try AsoboyError.check(asoboy_cart_new([UInt8](rom), rom.count, &out))
        ptr = out!
    }

    /// Constructs a new cartridge, checking for cartridge integrity.
    ///
    /// Parses the header from the ROM, then initializes the appropriate memory
    /// bank controller. The checksums in the header must match the ROM.
    ///
    /// - Parameter rom: ROM data.
    /// - Throws: An error when the cartridge could not be constructed. This
    ///   will be due to invalid header bytes, a bad checksum, or an unsupported
    ///   cartridge type.
    public init(checked rom: Data) throws(AsoboyError) {
        var out: OpaquePointer?
        try AsoboyError.check(asoboy_cart_new_checked([UInt8](rom), rom.count, &out))
        ptr = out!
    }

    deinit {
        asoboy_cart_free(ptr)
    }

    /// Gives up ownership of the instance.
    consuming func take() -> OpaquePointer {
        let ptr = ptr
        discard self
        return ptr
    }

    /// Parsed cartridge header.
    public var header: Header {
        var head = asoboy_cart_header_t()
        AsoboyError.assert(asoboy_cart_header(ptr, &head))
        return .init(head)
    }

    /// Flashes data onto the cartridge's RAM.
    ///
    /// Data beyond the size of the RAM is ignored. If there is less data than
    /// the size of the RAM, the remainder is left unchanged.
    ///
    /// - Parameter data: Saved data.
    /// - Throws: An error if the operation could not be completed, in which case
    ///   the RAM is unchanged.
    public mutating func flash(data: Data) throws(AsoboyError) {
        try AsoboyError.check(asoboy_cart_flash(ptr, [UInt8](data), data.count))
    }

    /// Dumps contents of the cartridge's RAM.
    ///
    /// The amount of data may differ from the RAM size in the header, which
    /// does not include RAM that is built into the mapper.
    ///
    /// - Throws: An error if the operation could not be completed.
    /// - Returns: Contents of the cartridge's RAM.
    public mutating func dump() throws(AsoboyError) -> Data {
        // Query RAM size
        var len = 0
        try AsoboyError.check(asoboy_cart_dump(ptr, nil, &len))
        // Dump RAM as data
        var data = [UInt8](repeating: 0, count: len)
        try AsoboyError.check(asoboy_cart_dump(ptr, &data, &len))
        return Data(data)
    }
}

extension Cartridge {
    /// Checks if a cartridge can be constructed from a ROM.
    ///
    /// Cartridge integrity is not checked, as games with bad checksums can
    /// still be played. To check that the checksums in the header match the
    /// ROM, use ``init(checked:)``.
    ///
    /// - Parameter rom: ROM data.
    /// - Throws: An error if the ROM contained invalid header bytes, or if the
    ///   cartridge type is unsupported.
    public static func check(rom: Data) throws(AsoboyError) {
        try AsoboyError.check(asoboy_cart_check([UInt8](rom), rom.count))
    }

    /// Calculates the header checksum.
    ///
    /// An 8-bit checksum computed from the cartridge header bytes.
    ///
    /// - Parameter rom: ROM data.
    /// - Throws: An error if the ROM is missing header bytes.
    /// - Returns: Calculated checksum.
    public static func hchk(rom: Data) throws(AsoboyError) -> UInt8 {
        var out: UInt8 = 0
        try AsoboyError.check(asoboy_cart_hchk([UInt8](rom), rom.count, &out))
        return out
    }

    /// Calculates the global checksum.
    ///
    /// A 16-bit checksum computed from the entire cartridge ROM (excluding the
    /// two bytes of the checksum itself). This checksum is not usually
    /// verified.
    ///
    /// - Parameter rom: ROM data.
    /// - Throws: An error if the ROM is missing header bytes.
    /// - Returns: Calculated checksum.
    public static func gchk(rom: Data) throws(AsoboyError) -> UInt16 {
        var out: UInt16 = 0
        try AsoboyError.check(asoboy_cart_gchk([UInt8](rom), rom.count, &out))
        return out
    }
}
