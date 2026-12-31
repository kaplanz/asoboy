import type { Sample } from "asoboy";
import { GameBoy } from "asoboy";

import { QUEUE } from "./writer";

/**
 * Highest clock frequency (in hertz).
 *
 * Keeps arithmetic exact, and is well beyond what can be emulated.
 */
const LIMIT = 2 ** 32 - 1;

/**
 * Audio sample filter.
 *
 * Averages samples to a fixed rate of `SAMPLE`, whatever the speed of the
 * emulator.
 */
export class Filter {
  /** Clock frequency. */
  private clock = GameBoy.CLOCK;

  /** Fractional accumulator. */
  private acc = 0;

  /** Weighted total of samples awaiting output. */
  private sum: Sample = { lt: 0, rt: 0 };

  /**
   * Pushes a sample taken at the provided clock frequency.
   *
   * Returns samples to output, if any are due. Each is the average of all
   * samples over its duration, weighted by time.
   */
  push(sample: Sample, freq: number): Sample[] {
    // Count due outputs
    //
    // Each sample is worth `AUDIO / freq` seconds, and each output is worth
    // `1 / SAMPLE` seconds. Scaling both by `SAMPLE * freq` allows for integer
    // arithmetic, as `SAMPLE * AUDIO` is the clock frequency.
    freq = Math.min(Math.max(freq, 1), LIMIT);
    const next = this.acc + this.clock;
    const count = Math.floor(next / freq);

    // Average samples
    //
    // A sample may straddle several outputs. The first uses only what it still
    // needs, which is nothing if the speed has since dropped far enough. What
    // is left after the last is kept for the next.
    const need = Math.min(Math.max(freq - this.acc, 0), this.clock);
    this.sum.lt += sample.lt * need;
    this.sum.rt += sample.rt * need;
    const span = Math.max(freq, this.acc);
    const out = { lt: this.sum.lt / span, rt: this.sum.rt / span };
    this.acc = next % freq;
    if (count > 0) {
      this.sum = { lt: sample.lt * this.acc, rt: sample.rt * this.acc };
    }

    // Limit outputs to what can be queued
    return Array.from({ length: Math.min(count, QUEUE) }, (_, idx) =>
      idx === 0 ? out : sample,
    );
  }
}
