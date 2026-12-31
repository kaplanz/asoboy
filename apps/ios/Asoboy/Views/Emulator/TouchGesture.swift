//
//  TouchGesture.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

import SwiftUI

/// A gesture that follows a touch from the moment it lands.
struct TouchGesture: UIGestureRecognizerRepresentable {
    /// Touch callback, with no location once the touch ends.
    let call: (CGPoint?) -> Void

    func makeUIGestureRecognizer(context: Context) -> Recognizer {
        Recognizer()
    }

    func handleUIGestureRecognizerAction(_ recognizer: Recognizer, context: Context) {
        switch recognizer.state {
        case .began, .changed:
            call(context.converter.localLocation)
        default:
            call(nil)
        }
    }

    final class Recognizer: UIGestureRecognizer {
        override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
            // Follow only the first touch
            guard state == .possible else {
                return touches.forEach { ignore($0, for: event) }
            }
            state = .began
        }

        override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent) {
            state = .changed
        }

        override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent) {
            state = .ended
        }

        override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent) {
            state = .cancelled
        }

        // Never wait on other gestures
        override func shouldRequireFailure(of other: UIGestureRecognizer) -> Bool { false }
        override func canPrevent(_ other: UIGestureRecognizer) -> Bool { false }
        override func canBePrevented(by other: UIGestureRecognizer) -> Bool { false }
    }
}
