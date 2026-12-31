import type { Button } from "asoboy";
import { Cartridge, GameBoy } from "asoboy";

import { Filter } from "./filter";
import { Writer } from "./writer";

/**
 * Maximum cycle batch size.
 */
const BATCH = 4096;

/**
 * Audio sample divider.
 *
 * Number of clock cycles between audio samples.
 */
const AUDIO = 32;

/**
 * Longest time to catch up on (in milliseconds).
 */
const LIMIT = 100;

/**
 * Message from the page to the emulator.
 */
export type Command =
  /** Starts emulation. */
  | { type: "start" }
  /** Stops emulation. */
  | { type: "stop" }
  /** Resets the emulator. */
  | { type: "reset" }
  /** Changes emulation speed. */
  | { type: "speed"; value: number }
  /** Inserts a game cartridge. */
  | { type: "insert"; rom: Uint8Array }
  /** Presses a button. */
  | { type: "press"; button: Button }
  /** Releases a button. */
  | { type: "release"; button: Button }
  /** Connects the audio output. */
  | { type: "audio"; port: MessagePort }
  /** Discards queued audio. */
  | { type: "clear" };

/**
 * Message from the emulator to the page.
 */
export type Reply =
  /** Emulator is listening for commands. */
  | { type: "ready" }
  /** Cartridge was inserted, unless there was an error. */
  | { type: "insert"; error?: unknown }
  /** Video frame was completed. */
  | { type: "frame"; frame: Uint8Array };

/**
 * Emulator context.
 */
const ctx = {
  /** Running status. */
  run: false,
  /** Emulated clock speed. */
  spd: 1.0,
  /** Timer handle. */
  tid: undefined as number | undefined,
  /** Clock instant. */
  clk: 0,
  /** Cycles since the clock instant. */
  idx: 0,
  /** Total counter. */
  total: 0,
  /** Audio filter. */
  filter: new Filter(),
  /** Audio sample writer. */
  apu: undefined as Writer | undefined,
};

/**
 * Emulator instance.
 */
const emu = new GameBoy();

/**
 * Sends a message to the page.
 */
function reply(msg: Reply, transfer: Transferable[] = []) {
  self.postMessage(msg, { transfer });
}

/**
 * Restarts emulation timing.
 */
function retime() {
  // Cancel pending wakeup
  clearTimeout(ctx.tid);
  // Reset clock synchronization
  ctx.clk = performance.now();
  ctx.idx = 0;
  // Restart emulation loop
  if (ctx.run && ctx.spd > 0) loop();
}

/**
 * Runs all batches that are due, then waits for the next.
 */
function loop() {
  // Compute emulated clock frequency
  const clock = ctx.spd * GameBoy.CLOCK;
  // Compute time of next batch
  const next = () => ctx.clk + (ctx.idx * 1000) / clock;

  // Avoid runaway emulation
  //
  // After a stall, skip any time beyond the limit. Only batches due by now are
  // run, so that messages are still received if emulation can't keep up.
  const now = performance.now();
  ctx.clk += Math.max(now - next() - LIMIT, 0);

  // Run pending batches
  while (next() <= now) batch(clock);

  // Play audio samples
  ctx.apu?.flush();

  // Synchronize thread
  //
  // Ensures the thread doesn't exceed nominal frequency as configured.
  ctx.tid = self.setTimeout(loop, next() - performance.now());
}

/**
 * Emulates a single batch of cycles.
 */
function batch(clock: number) {
  // Batch execution
  //
  // Running several cycles together allows for more efficient operation, as
  // bookkeeping every cycle is unnecessary. Each batch is limited to about a
  // millisecond, so it is smaller at lower frequencies.
  const size = Math.min(Math.max(1, Math.trunc(clock / 1024)), BATCH);
  for (let tick = 0; tick < size; tick++) {
    // Cycle emulator
    //
    // Advances the emulator by a single virtual clock cycle.
    emu.cycle();

    // Sample audio
    //
    // Audio is downsampled to a more reasonable frequency, as practically
    // generating samples each cycle is unnecessary.
    if (ctx.total % AUDIO === 0) {
      for (const sample of ctx.filter.push(emu.sample(), clock)) {
        ctx.apu?.push(sample);
      }
    }

    // Sample video
    //
    // Video is sampled only once per vsync, then the emulator indicates it has
    // completed drawing the frame.
    if (emu.vsync()) {
      const frame = emu.frame();
      reply({ type: "frame", frame }, [frame.buffer]);
    }

    // Count clocked cycle
    ctx.idx++;
    ctx.total++;
  }
}

/**
 * Inserts a game cartridge.
 */
function insert(rom: Uint8Array) {
  try {
    emu.insert(new Cartridge(rom));
    reply({ type: "insert" });
  } catch (error) {
    reply({ type: "insert", error });
  }
}

/**
 * Handles a message from the page.
 */
self.onmessage = ({ data: msg }: MessageEvent<Command>) => {
  switch (msg.type) {
    case "start":
      ctx.run = true;
      ctx.apu?.start();
      retime();
      break;
    case "stop":
      ctx.run = false;
      ctx.apu?.pause();
      retime();
      break;
    case "reset":
      emu.reset();
      ctx.apu?.clear();
      break;
    case "speed":
      ctx.spd = msg.value;
      ctx.apu?.clear();
      retime();
      break;
    case "insert":
      insert(msg.rom);
      break;
    case "press":
      emu.press(msg.button);
      break;
    case "release":
      emu.release(msg.button);
      break;
    case "audio":
      ctx.apu = new Writer(msg.port);
      if (ctx.run) ctx.apu.start();
      break;
    case "clear":
      ctx.apu?.clear();
      break;
  }
};

// Start receiving commands
reply({ type: "ready" });
