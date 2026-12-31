//
//  Header.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI

extension Cartridge {
    /// Cartridge header.
    ///
    /// Information about the ROM and the cartridge containing it.
    public struct Header: Hashable, Sendable {
        /// Game information.
        public let about: About
        /// Data integrity.
        public let check: Check
        /// Mapper hardware.
        public let mapper: Mapper
        /// Memory hardware.
        public let memory: Memory
        /// Model compatibility.
        public let compat: Compat
    }
}

extension Cartridge.Header {
    /// Game information.
    public struct About: Hashable, Sendable {
        /// Title.
        ///
        /// The title of the game in uppercase ASCII.
        public let title: String?
        /// Destination code.
        public let region: Region
        /// Mask ROM version number.
        ///
        /// Version number of the game.
        public let version: UInt8
    }

    /// Destination code.
    ///
    /// Whether this version of the game is intended to be sold in Japan or
    /// elsewhere.
    public enum Region: Hashable, Sendable {
        /// Worldwide release.
        case world
        /// Japanese exclusive.
        case japan
    }

    /// Data integrity.
    public struct Check: Hashable, Sendable {
        /// Nintendo logo.
        ///
        /// Whether the cartridge was officially licensed by Nintendo.
        /// Cartridges must include the expected bytes to render Nintendo's logo
        /// in the boot ROM.
        public let logo: Bool
        /// Header checksum.
        ///
        /// An 8-bit checksum computed from the cartridge header bytes.
        public let hchk: UInt8
        /// Global checksum.
        ///
        /// A 16-bit checksum computed from the entire cartridge ROM (excluding
        /// these two bytes). This checksum is not usually verified.
        public let gchk: UInt16
    }

    /// Mapper hardware.
    ///
    /// What kind of hardware is present on the cartridge. Used to access ROM
    /// and RAM beyond what can be addressed directly, and may provide
    /// additional features, such as a real-time clock, a rumble motor, or an
    /// infrared port.
    ///
    /// Where a mapper comes in several variants, the associated values are
    /// whether the cartridge has external RAM (`exram`), a battery to keep
    /// saved games (`power`), a real-time clock (`clock`), and a rumble motor
    /// (`motor`).
    ///
    /// Not all mappers are currently supported.
    public enum Mapper: Hashable, Sendable {
        /// No mapper.
        case none(exram: Bool, power: Bool)
        /// Memory bank controller 1 (MBC1).
        case mbc1(exram: Bool, power: Bool)
        /// Memory bank controller 2 (MBC2), with built-in RAM.
        case mbc2(power: Bool)
        /// Memory bank controller 3 (MBC3).
        case mbc3(exram: Bool, power: Bool, clock: Bool)
        /// Memory bank controller 5 (MBC5).
        case mbc5(exram: Bool, power: Bool, motor: Bool)
        /// Memory bank controller 6 (MBC6), with flash memory.
        case mbc6
        /// Memory bank controller 7 (MBC7), with an accelerometer.
        case mbc7
        /// MMM01, for collections of several games.
        case mmm01(exram: Bool, power: Bool)
        /// M161, for collections of several games.
        case m161
        /// Hudson HuC1, with an infrared port.
        case huC1
        /// Hudson HuC3, with an infrared port and a real-time clock.
        case huC3
        /// Game Boy Camera.
        case camera
    }

    /// Memory hardware.
    public struct Memory: Hashable, Sendable {
        /// ROM size.
        ///
        /// How much ROM is present on the cartridge, in bytes.
        public let romsz: UInt32
        /// RAM size.
        ///
        /// How much RAM is present on the cartridge, if any, in bytes.
        public let ramsz: UInt32
    }

    /// Model compatibility.
    public struct Compat: Hashable, Sendable {
        /// DMG flag.
        ///
        /// Whether this cartridge is compatible with the DMG model.
        public let dmg: Bool
        /// CGB flag.
        ///
        /// Whether this cartridge is compatible with the CGB model.
        public let cgb: Bool
        /// SGB flag.
        ///
        /// Whether this cartridge is compatible with the SGB model.
        public let sgb: Bool
    }
}

extension Cartridge.Header {
    init(_ head: asoboy_cart_header_t) {
        about = .init(
            title: withUnsafeBytes(of: head.about.title) { title in
                title.first == 0 ? nil : String(decoding: title.prefix { $0 != 0 }, as: UTF8.self)
            },
            region: .init(head.about.region),
            version: head.about.version,
        )
        check = .init(logo: head.check.logo, hchk: head.check.hchk, gchk: head.check.gchk)
        mapper = .init(head)
        memory = .init(romsz: head.memory.romsz, ramsz: head.memory.ramsz)
        compat = .init(dmg: head.compat.dmg, cgb: head.compat.cgb, sgb: head.compat.sgb)
    }
}

extension Cartridge.Header.Mapper {
    init(_ head: asoboy_cart_header_t) {
        let (exram, power) = (head.extras.exram, head.extras.power)
        self =
            switch head.mapper {
            case ASOBOY_CART_MAPPER_NONE: .none(exram: exram, power: power)
            case ASOBOY_CART_MAPPER_MBC1: .mbc1(exram: exram, power: power)
            case ASOBOY_CART_MAPPER_MBC2: .mbc2(power: power)
            case ASOBOY_CART_MAPPER_MBC3:
                .mbc3(exram: exram, power: power, clock: head.extras.clock)
            case ASOBOY_CART_MAPPER_MBC5:
                .mbc5(exram: exram, power: power, motor: head.extras.motor)
            case ASOBOY_CART_MAPPER_MBC6: .mbc6
            case ASOBOY_CART_MAPPER_MBC7: .mbc7
            case ASOBOY_CART_MAPPER_MMM01: .mmm01(exram: exram, power: power)
            case ASOBOY_CART_MAPPER_M161: .m161
            case ASOBOY_CART_MAPPER_HUC1: .huC1
            case ASOBOY_CART_MAPPER_HUC3: .huC3
            case ASOBOY_CART_MAPPER_CAMERA: .camera
            default: fatalError("unknown mapper: \(head.mapper.rawValue)")
            }
    }
}

extension Cartridge.Header.Region {
    init(_ region: asoboy_cart_region_t) {
        self =
            switch region {
            case ASOBOY_CART_REGION_WORLD: .world
            case ASOBOY_CART_REGION_JAPAN: .japan
            default: fatalError("unknown region: \(region.rawValue)")
            }
    }
}
