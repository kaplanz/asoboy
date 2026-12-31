//
//  AsoboyError.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI
import Foundation

/// Library error.
///
/// Contains the reason that an operation failed.
public struct AsoboyError: Error {
    /// Description of this error alone.
    let message: String
    /// Direct cause of the error, if any.
    public let underlyingError: (any Error)?
}

extension AsoboyError {
    /// Gets the last error on the calling thread.
    ///
    /// Must be called on the thread of the failed operation, before calling any
    /// other library function.
    static func last() -> Self {
        // Copy each description
        let chain = sequence(first: asoboy_error_last()) { asoboy_error_source($0) }
            .prefix { $0 != nil }
            .map { String(cString: asoboy_strerror($0)) }
        // Nest each error within the one it caused
        let error = chain.reversed().reduce(nil) { cause, message in
            Self(message: message, underlyingError: cause)
        }
        return error ?? .init(message: "unknown error", underlyingError: nil)
    }

    /// Checks the result of an operation.
    static func check(_ res: asoboy_result_t) throws(Self) {
        guard res == ASOBOY_OK else { throw .last() }
    }

    /// Checks the result of an operation that only fails due to a bug.
    static func assert(_ res: asoboy_result_t) {
        guard res == ASOBOY_OK else { fatalError(last().description) }
    }
}

extension AsoboyError: CustomNSError {
    /// Direct cause of the error, for conversion to `NSError`.
    public var errorUserInfo: [String: Any] {
        underlyingError.map { [NSUnderlyingErrorKey: $0] } ?? [:]
    }
}

extension AsoboyError: CustomStringConvertible {
    /// Description of the error, followed by each of its underlying causes.
    public var description: String {
        underlyingError.map { "\(message): \($0)" } ?? message
    }
}

extension AsoboyError: LocalizedError {
    /// Description of this error alone, without its underlying causes.
    public var errorDescription: String? {
        message
    }

    /// Description of the underlying causes, if any.
    public var failureReason: String? {
        underlyingError.map { "\($0)" }
    }
}
