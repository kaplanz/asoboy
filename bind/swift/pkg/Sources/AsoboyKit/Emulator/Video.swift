//
//  Video.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI
import Foundation

extension GameBoy {
    /// Clock cycles per frame.
    ///
    /// Video frame refresh occurs every 70,224 clock cycles. When running at
    /// the full 4 MiHz, this equates to a frequency of ~59.7275 Hz.
    public static let frame: UInt32 = ASOBOY_FRAME

    /// Display resolution.
    ///
    /// Width and height in pixels.
    public static let lcd = (wd: 160, ht: 144)

    /// Checks if a frame is ready to be rendered.
    ///
    /// While the display is enabled, this is true for exactly one cycle out of
    /// every 70,224.
    ///
    /// - Returns: Whether a frame is ready.
    public func vsync() -> Bool {
        asoboy_vsync(ptr)
    }

    /// Gets the current video framebuffer.
    ///
    /// If called before ``vsync()`` is true, the frame may be partially drawn.
    ///
    /// Pixels are stored in row-major order, as `lcd.ht` rows of `lcd.wd`
    /// pixels. Values range from 0 (lightest) to 3 (darkest).
    ///
    /// - Returns: Pixel data.
    public func frame() -> Data {
        Data(bytes: asoboy_frame(ptr), count: Self.lcd.wd * Self.lcd.ht)
    }
}
