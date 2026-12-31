//
//  Input.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI

extension GameBoy {
    /// Joypad inputs.
    ///
    /// Represents the 4 face buttons and directional inputs on the joypad.
    public enum Button: CaseIterable, Hashable, Sendable {
        /// Game button: A
        case a
        /// Game button: B
        case b
        /// Menu button: Select
        case select
        /// Menu button: Start
        case start
        /// D-pad input: Right
        case right
        /// D-pad input: Left
        case left
        /// D-pad input: Up
        case up
        /// D-pad input: Down
        case down
    }
}

extension GameBoy.Button {
    /// Corresponding library constant.
    fileprivate var raw: asoboy_button_t {
        switch self {
        case .a: ASOBOY_BUTTON_A
        case .b: ASOBOY_BUTTON_B
        case .select: ASOBOY_BUTTON_SELECT
        case .start: ASOBOY_BUTTON_START
        case .right: ASOBOY_BUTTON_RIGHT
        case .left: ASOBOY_BUTTON_LEFT
        case .up: ASOBOY_BUTTON_UP
        case .down: ASOBOY_BUTTON_DOWN
        }
    }
}

extension GameBoy {
    /// Presses a button.
    ///
    /// Takes effect on the next call to ``cycle()``. If the button is already
    /// pressed, this is a no-op.
    ///
    /// - Parameter button: Button to press.
    public func press(_ button: Button) {
        AsoboyError.assert(asoboy_press(ptr, button.raw))
    }

    /// Releases a button.
    ///
    /// Takes effect on the next call to ``cycle()``. If the button is not
    /// pressed, this is a no-op.
    ///
    /// - Parameter button: Button to release.
    public func release(_ button: Button) {
        AsoboyError.assert(asoboy_release(ptr, button.raw))
    }
}
