//
//  Emulator.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2025-01-09.
//

import AsoboyKit
import Foundation
import SwiftUI

@Observable
final class Emulator {
    /// Emulator core.
    private var core: GameBoy = .init()
    /// Inserted game.
    private(set) var game: Game?

    /// Prepares system.
    func prepare(_ game: Game) throws {
        // Create cart
        var cart = try Cartridge(rom: game.data)
        if let save = game.save {
            try cart.flash(data: save)
        }
        // Insert cart
        core.insert(cart: cart)
        // Retain game
        self.game = game
    }

    /// Starts emulation.
    func start() {
        self.core.start()
    }

    /// Plays a game.
    ///
    /// Prepares the system, then starts emulation.
    func play(_ game: Game) throws {
        // Prepare system
        try self.prepare(game)
        // Start emulator
        self.start()
    }

    /// Stops emulation.
    func stop() throws {
        // Pause emulator
        self.core.pause()
        // Save screenshot
        self.screenshot()
        // Eject cartridge
        let cart = core.eject()
        // Stop emulator
        self.core.stop()
        // Update save RAM
        if var cart, cart.header.mapper.power == true {
            game?.save = try cart.dump()
        }
    }

    /// Pause emulation.
    func pause(_ state: Bool = true) {
        // Save screenshot
        self.screenshot()
        // Pause emulator
        (state ? core.pause : core.start)()
    }

    /// Reset emulator.
    func reset(_ kind: Reset) {
        core.reset(kind)
    }

    /// Save screenshot.
    func screenshot() {
        game?.icon = core.video.image.map { UIImage(cgImage: $0) }
    }

    /// Change speed.
    func speed(_ speed: Speed) {
        core.speed(speed)
    }

    /// Video frame.
    var frame: CGImage? {
        core.video.image
    }

    /// Forward user input.
    func input(_ input: AsoboyKit.GameBoy.Button, state: Bool) {
        core.input.queue.push((input, state))
    }

    /// Report performance.
    func report() -> Double {
        core.report()
    }
}
