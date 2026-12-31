//
//  Filter.swift
//  Asoboy
//
//  Created by Zakhary Kaplan on 2026-12-31.
//

extension Audio {
    /// Audio sample filter.
    ///
    /// Averages samples to a fixed rate of ``SAMPLE``, whatever the speed of
    /// the emulator.
    struct Filter {
        /// Fractional accumulator.
        private var acc: UInt32 = 0
        /// Weighted total of samples awaiting output.
        private var sum: (lt: Float, rt: Float) = (0, 0)

        /// Pushes a sample taken at the provided clock frequency.
        ///
        /// # Returns
        ///
        /// Samples to output, if any are due. Each is the average of all
        /// samples over its duration, weighted by time.
        mutating func push(
            _ sample: Sample, freq: UInt32
        ) -> LazyMapSequence<Range<Int>, Sample> {
            // Count due outputs
            //
            // Each sample is worth `AUDIO / freq` seconds, and each output is
            // worth `1 / SAMPLE` seconds. Scaling both by `SAMPLE * freq`
            // allows for integer arithmetic, as `SAMPLE * AUDIO` is the clock
            // frequency.
            let freq = max(freq, 1)
            let next = UInt64(acc) + UInt64(CLOCK)
            let count = Int(next / UInt64(freq))

            // Average samples
            //
            // A sample may straddle several outputs. The first uses only what
            // it still needs, which is nothing if the speed has since dropped
            // far enough. What is left after the last is kept for the next.
            let need = Float(min(freq - min(acc, freq), CLOCK))
            sum.lt += sample.lt * need
            sum.rt += sample.rt * need
            let span = Float(max(freq, acc))
            let out = Sample(lt: sum.lt / span, rt: sum.rt / span)
            acc = UInt32(next % UInt64(freq))
            if count > 0 {
                sum = (sample.lt * Float(acc), sample.rt * Float(acc))
            }

            // Limit outputs to what can be queued
            return (0..<min(count, QUEUE)).lazy.map { $0 == 0 ? out : sample }
        }
    }
}
