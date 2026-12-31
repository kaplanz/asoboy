//
//  Input.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2025-08-11.
//

import AsoboyKit
import Foundation

extension Input {
    /// A single input event.
    typealias Event = (input: AsoboyKit.GameBoy.Button, state: Bool)
}

/// Input driver.
final class Input {
    /// Event storage.
    let queue: RingBuffer<Event> = .init(capacity: 64)
}
