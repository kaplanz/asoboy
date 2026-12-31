import { GameBoy } from "asoboy";

import type { Screen } from "./parts/screen";
import type { Stereo } from "./parts/stereo";

import { SAMPLE } from "./parts/stereo";

/**
 * Application state.
 */
export class App {
  /**
   * Application context.
   */
  ctx = {
    /** Running status. */
    run: false,
    /** Emulated clock speed. */
    spd: 1.0,
    /** Animation frame handle. */
    tid: undefined as number | undefined,
    /** Audio sample accumulator. */
    acc: 0,
    /** Previous frame timestamp. */
    prv: undefined as number | undefined,
  };

  /**
   * Emulator instance.
   */
  emu = new GameBoy();

  /**
   * Graphical state.
   */
  gui = {
    /** Speaker model. */
    apu: undefined as Stereo | undefined,
    /** Display model. */
    lcd: undefined as Screen | undefined,
  };

  /**
   * Request application redraw.
   */
  draw: () => void = () => {};

  /**
   * Starts emulation.
   */
  start() {
    // Update running state
    this.ctx.run = true;
    // Start emulation loop
    this.ctx.tid ??= requestAnimationFrame(this.loop.bind(this));
    // Redraw application
    this.draw();
  }

  /**
   * Stops emulation.
   */
  stop() {
    // Update running state
    this.ctx.run = false;
    // Stop emulation loop
    if (this.ctx.tid) {
      cancelAnimationFrame(this.ctx.tid);
      this.ctx.tid = undefined;
    }
    // Reset frame timestamp
    this.ctx.prv = undefined;
    // Redraw application
    this.draw();
  }

  /**
   * Change emulation speed.
   */
  speed(value: number) {
    this.ctx.spd = value;
  }

  /**
   * Animates a single animation frame.
   *
   * This may execute several emulated cycles, depending on how much time has
   * elapsed.
   */
  private loop(now: number) {
    // Schedule next frame
    this.ctx.tid = requestAnimationFrame(this.loop.bind(this));

    // No-op if not running
    if (!this.ctx.run) return;

    // Compute elapsed time
    //
    // Number of cycles to emulate depends on much time has elapsed since the
    // last frame. Avoid runaway emulation by limiting to at most 100ms.
    const delta = Math.min(now - (this.ctx.prv ?? now), 100) / 1000;
    // Update timestamp
    this.ctx.prv = now;

    // Compute emulated clock frequency
    const clock = this.ctx.spd * GameBoy.CLOCK;

    // Iterate pending cycles
    for (let tick = 0; tick < clock * delta; tick++) {
      // Emulate a single cycle
      this.emu.cycle();

      // Advance fractional accumulator
      this.ctx.acc += SAMPLE;
      // Sample audio output on each accumulated period
      if (this.ctx.acc >= clock) {
        this.ctx.acc -= clock;
        // Fetch current sample
        const sample = this.emu.sample();
        // Play sample
        this.gui.apu?.play(sample);
      }

      // Redraw on vertical sync
      if (this.gui.lcd && this.emu.vsync()) {
        // Get next frame
        const frame = this.emu.frame();
        // Redraw display
        this.gui.lcd.redraw(frame);
      }
    }
  }
}
