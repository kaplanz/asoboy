//
//  Audio.swift
//  AsoboyKit
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

internal import AsoboyFFI

extension GameBoy {
    /// Audio sample.
    ///
    /// Represents a pair of stereo channel outputs. Samples are 32-bit
    /// pulse-code modulated floating point values that are linearly scaled
    /// between -1 and 1.
    public struct Sample: Hashable, Sendable {
        /// Left channel.
        public let lt: Float
        /// Right channel.
        public let rt: Float

        /// Constructs a new audio sample.
        public init(lt: Float, rt: Float) {
            self.lt = lt
            self.rt = rt
        }
    }

    /// Samples audio output.
    ///
    /// Returns an audio sample with internal channels already mixed. Call this
    /// as needed to obtain the desired output sample rate.
    ///
    /// - Returns: Audio sample.
    public func sample() -> Sample {
        let raw = asoboy_sample(ptr)
        return .init(lt: raw.lt, rt: raw.rt)
    }
}
