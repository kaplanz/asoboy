//
//  Media.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2025-08-08.
//

import AsoboyKit
import Foundation
import Synchronization

/// Media driver.
final class Media: Sendable {
    /// Request events.
    internal let request: Mutex<Request?> = .init(nil)
    internal enum Request: ~Copyable {
        case insert(Cartridge)
        case eject
    }

    /// Response event.
    internal let respond: Mutex<Response?> = .init(nil)
    internal enum Response: ~Copyable {
        case eject(Cartridge)
        case empty
    }

    /// Insert a cartridge.
    func insert(_ cart: consuming Cartridge) {
        // Insert cartridge
        var cart: Cartridge? = cart
        request.withLock { event in
            event = .insert(cart.take()!)
        }
    }

    /// Eject the cartridge.
    func eject() -> Cartridge? {
        // Request ejection
        request.withLock { event in
            event = .eject
        }
        // Return cartridge
        while true {
            // Loop until response
            guard let event = respond.withLock({ $0.take() }) else {
                continue
            }
            // Handle response
            switch consume event {
            case .eject(let cart):
                return cart
            case .empty:
                return nil
            }
        }
    }
}
