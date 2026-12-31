//
//  Audio.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2025-08-06.
//

import AVFoundation
import AsoboyKit
import Foundation

extension Audio {
    /// A single audio sample.
    typealias Sample = AsoboyKit.GameBoy.Sample
}

/// Audio publisher.
@Observable
final class Audio {
    /// Sample writer.
    private let writer: Writer
    /// Sample reader.
    private let reader: Reader

    init() {
        let ring: RingBuffer<Sample> = .init(capacity: QUEUE)
        writer = .init(ring: ring)
        reader = .init(ring: ring)
    }

    /// Publish an audio sample.
    func push(sample: Sample) {
        writer.push(sample)
    }

    /// Resume audio.
    func start() {
        try? reader.engine.start()
    }

    /// Stop audio.
    func stop() {
        reader.engine.stop()
    }

    /// Pause audio.
    func pause() {
        reader.engine.pause()
    }

    /// Reset audio.
    func reset() {
        // Reset engine
        reader.engine.reset()
        // Clear buffer
        reader.clear()
    }

    /// Re-time audio.
    func retime() {
        // Stop engine
        self.stop()
        // Clear old samples
        reader.clear()
        // Start engine
        self.start()
    }
}

extension Audio {
    /// Audio sample writer.
    private struct Writer {
        /// Sample producer.
        let ring: RingBuffer<Sample>

        /// Push an audio sample.
        func push(_ sample: Sample) {
            ring.push(sample)
        }
    }

    /// Audio sample reader.
    @Observable
    fileprivate final class Reader {
        fileprivate let engine: AVAudioEngine = .init()
        fileprivate var source: AVAudioSourceNode!
        fileprivate let worker: AVAudioConverter!
        fileprivate let ring: RingBuffer<Sample>
        fileprivate let buffer: AVAudioPCMBuffer!
        /// Wait for samples.
        ///
        /// Raised once the queue runs dry or is cleared, and lowered once it is
        /// half full.
        @ObservationIgnored @Atomic fileprivate var wait: Bool = true

        deinit {
            engine.stop()
        }

        init(ring: RingBuffer<Sample>) {
            // Retain sample queue
            self.ring = ring

            // Initialize converter
            let worker = AVAudioConverter(
                from: AVAudioFormat(
                    commonFormat: .pcmFormatFloat32,
                    sampleRate: Double(SAMPLE),
                    channels: 2,
                    interleaved: false,
                )!,
                to: engine.outputNode.outputFormat(forBus: 0)
            )!
            self.worker = worker

            // Declare input buffer
            buffer = .init(pcmFormat: worker.inputFormat, frameCapacity: 1 << 12)

            // Create source node
            source = .init { [weak self] _, _, _, audioBufferList -> OSStatus in
                guard let self else { return noErr }

                // Resample data from emulator
                self.resample(ioData: audioBufferList)
                return noErr
            }

            // Connect audio graph
            engine.attach(source)
            engine.connect(source, to: engine.mainMixerNode, format: worker.outputFormat)

            // Start audio engine
            try? self.engine.start()
        }

        /// Clear the queue, then wait for more samples.
        func clear() {
            ring.clear()
            wait = true
        }

        private func refill(numberOfFrames: AVAudioPacketCount) -> AVAudioPCMBuffer {
            // Get pointers to audio channels
            let data = (
                lt: buffer.floatChannelData![0],
                rt: buffer.floatChannelData![1],
            )

            // Sample input from emulator
            var counter = 0
            while counter < numberOfFrames {
                // Fetch sample from emulator
                guard let sample = ring.pop() else { break }

                // Add sample to input buffer
                data.lt[counter] = sample.lt
                data.rt[counter] = sample.rt

                // Increment sample counter
                counter += 1

                // Ensure no overflow
                guard counter < buffer.frameCapacity else { break }
            }

            // Update source buffer's frame length
            buffer.frameLength = .init(counter)

            // Return the refilled source buffer
            return buffer
        }

        private func resample(ioData: UnsafeMutablePointer<AudioBufferList>) {
            // Create output audio buffer
            guard
                let output = AVAudioPCMBuffer(
                    pcmFormat: worker.outputFormat,
                    bufferListNoCopy: ioData,
                )
            else { return }

            // Hold any conversion errors
            var error: NSError?

            // Conversion onto output buffer
            let status = worker.convert(to: output, error: &error) {
                [unowned self] numberOfFrames, inputStatus in
                // Stop waiting once half full
                if wait, ring.count >= QUEUE / 2 {
                    wait = false
                }
                // Only fill if we have enough data
                if !wait, ring.count > numberOfFrames {
                    // Tell converter data is available
                    inputStatus.pointee = .haveData
                    // Refill buffer with samples
                    return self.refill(numberOfFrames: numberOfFrames)
                } else {
                    // Wait for more samples
                    wait = true
                    // Tell converter there's no data
                    inputStatus.pointee = .noDataNow
                    return nil
                }
            }

            // Log any conversion errors
            if status == .error, let error {
                log.error("failed to convert audio: \(error.localizedDescription)")
            }
        }
    }
}
