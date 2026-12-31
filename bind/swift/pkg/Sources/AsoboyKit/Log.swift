//
//  Log.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI

/// Library logging.
///
/// Applies to the entire process.
public enum Log {
    /// Logging levels.
    ///
    /// Ordered from most to least severe, so that ``error`` is the lowest level
    /// and ``trace`` is the highest.
    public enum Level: UInt32, CaseIterable, Comparable, Sendable {
        /// Errors.
        ///
        /// Designates very serious errors.
        case error = 1
        /// Warnings.
        ///
        /// Designates hazardous situations.
        case warn
        /// Information.
        ///
        /// Designates useful information.
        case info
        /// Diagnostics.
        ///
        /// Designates lower priority information.
        case debug
        /// Verbose diagnostics.
        ///
        /// Designates very low priority, often extremely verbose, information.
        case trace

        public static func < (lhs: Self, rhs: Self) -> Bool {
            lhs.rawValue < rhs.rawValue
        }
    }

    /// Logging event.
    ///
    /// Describes a single logged message.
    public struct Event: Hashable, Sendable {
        /// Logging level of the message.
        public let level: Level
        /// Path of the library component that logged the message.
        ///
        /// Allows the callback to ignore messages from certain components.
        public let scope: String
        /// Formatted text of the message.
        public let message: String
    }

    /// Logging callback.
    ///
    /// Invoked on the thread that logged the message, and possibly on multiple
    /// threads concurrently. Must not call any library functions.
    public typealias Logger = @Sendable (_ event: Event) -> Void

    /// Initializes logging.
    ///
    /// May only be called once. Nothing is logged until a level is set with
    /// ``setLevel(_:)``.
    ///
    /// - Parameter logger: Callback to invoke for each message.
    /// - Throws: An error if logging is already initialized.
    public static func bootstrap(_ logger: @escaping Logger) throws(AsoboyError) {
        // Retained until the process exits
        let ctx = UnsafeMutablePointer<Logger>.allocate(capacity: 1)
        ctx.initialize(to: logger)
        let res = asoboy_log_init(
            { ctx, level, scope, msg in
                guard let ctx, let level = Level(rawValue: level.rawValue), let scope, let msg
                else { return }
                // Forward log message
                let event = Event(
                    level: level,
                    scope: String(cString: scope),
                    message: String(cString: msg),
                )
                ctx.assumingMemoryBound(to: Logger.self).pointee(event)
            }, ctx)
        // Release if unused
        if res != ASOBOY_OK {
            ctx.deinitialize(count: 1)
            ctx.deallocate()
        }
        try AsoboyError.check(res)
    }

    /// Sets the global maximum log level.
    ///
    /// May be called at any time. Messages above this level are discarded. If
    /// `nil`, logging is disabled, which is the default.
    ///
    /// - Parameter level: Maximum level to log.
    public static func setLevel(_ level: Level?) {
        asoboy_log_set_level(level.map { .init($0.rawValue) } ?? ASOBOY_LOG_OFF)
    }
}
