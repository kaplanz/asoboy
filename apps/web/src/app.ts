import type { Button } from "asoboy";

import type { Screen } from "./parts/screen";
import type { Command, Reply } from "./worker";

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
  };

  /**
   * Emulator worker.
   */
  private emu = new Worker(new URL("./worker.ts", import.meta.url), {
    type: "module",
  });

  /**
   * Cartridges awaiting insertion, oldest first.
   */
  private slot: Array<(error?: unknown) => void> = [];

  /**
   * Emulator readiness.
   *
   * Commands sent before the worker is listening could be lost.
   */
  private ready = new Promise<void>((resolve) => {
    this.emu.onmessage = ({ data: msg }: MessageEvent<Reply>) => {
      switch (msg.type) {
        case "ready":
          resolve();
          break;
        case "insert":
          this.slot.shift()?.(msg.error);
          break;
        case "frame":
          this.redraw(msg.frame);
          break;
      }
    };
  });

  /**
   * Graphical state.
   */
  gui = {
    /** Display model. */
    lcd: undefined as Screen | undefined,
  };

  /**
   * Request application redraw.
   */
  draw: () => void = () => {};

  constructor() {
    // Pause while hidden
    document.addEventListener("visibilitychange", () => this.sync());
  }

  /**
   * Starts emulation.
   */
  start() {
    // Update running state
    this.ctx.run = true;
    // Start emulation loop
    this.sync();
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
    this.sync();
    // Discard pending frame
    if (this.ctx.tid) {
      cancelAnimationFrame(this.ctx.tid);
      this.ctx.tid = undefined;
    }
    // Redraw application
    this.draw();
  }

  /**
   * Resets the emulator.
   */
  reset() {
    this.send({ type: "reset" });
  }

  /**
   * Change emulation speed.
   */
  speed(value: number) {
    this.ctx.spd = value;
    this.send({ type: "speed", value });
  }

  /**
   * Inserts a game cartridge.
   *
   * Rejects if the cartridge could not be constructed.
   */
  insert(rom: Uint8Array): Promise<void> {
    return new Promise((resolve, reject) => {
      this.slot.push((error) => (error ? reject(error) : resolve()));
      this.send({ type: "insert", rom });
    });
  }

  /**
   * Presses a button.
   */
  press(button: Button) {
    this.send({ type: "press", button });
  }

  /**
   * Releases a button.
   */
  release(button: Button) {
    this.send({ type: "release", button });
  }

  /**
   * Plays audio samples through a port.
   */
  play(port: MessagePort) {
    this.send({ type: "audio", port }, [port]);
  }

  /**
   * Discards queued audio samples.
   */
  clear() {
    this.send({ type: "clear" });
  }

  /**
   * Sends a command to the emulator.
   */
  private async send(msg: Command, transfer: Transferable[] = []) {
    await this.ready;
    this.emu.postMessage(msg, transfer);
  }

  /**
   * Runs the emulator only while the page is visible.
   */
  private sync() {
    this.send({ type: this.ctx.run && !document.hidden ? "start" : "stop" });
  }

  /**
   * Redraws the display on the next animation frame.
   */
  private redraw(frame: Uint8Array) {
    // Ignore frames once stopped
    if (!this.ctx.run) return;

    // Replace pending frame
    if (this.ctx.tid) cancelAnimationFrame(this.ctx.tid);
    this.ctx.tid = requestAnimationFrame(() => {
      this.ctx.tid = undefined;
      this.gui.lcd?.redraw(frame);
    });
  }
}
