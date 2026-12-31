import type { Sample } from "asoboy";

/**
 * Audio queue capacity (in samples), as a power of two.
 */
export const QUEUE = 1 << 13;

/**
 * Message from the emulator to the audio thread.
 */
export type Signal =
  /** Resumes playback. */
  | { type: "start" }
  /** Pauses playback, keeping queued samples. */
  | { type: "pause" }
  /** Discards queued samples. */
  | { type: "clear" }
  /** Queues samples, with interleaved channels starting with the left. */
  | { type: "push"; data: Float32Array };

/**
 * Audio sample writer.
 *
 * Samples are stored by the audio thread, which reports how many it has read.
 */
export class Writer {
  /** Samples read. */
  private rd = 0;

  /** Samples written. */
  private wr = 0;

  /** Samples awaiting sending. */
  private buf: number[] = [];

  constructor(private port: MessagePort) {
    // Reports sent before the queue was cleared are out of date
    port.onmessage = ({ data: rd }: MessageEvent<number>) => {
      this.rd = Math.max(this.rd, rd);
    };
  }

  /**
   * Checks if the queue is full.
   */
  get full(): boolean {
    return this.wr - this.rd >= QUEUE;
  }

  /**
   * Pushes a sample.
   *
   * If the queue is full, the pushed sample is dropped.
   */
  push({ lt, rt }: Sample) {
    if (this.full) return;
    this.buf.push(lt, rt);
    this.wr++;
    // Nothing more can be pushed
    if (this.full) this.flush();
  }

  /**
   * Sends all pushed samples to the audio thread.
   */
  flush() {
    if (this.buf.length === 0) return;
    const data = Float32Array.from(this.buf);
    this.buf = [];
    this.send({ type: "push", data }, [data.buffer]);
  }

  /**
   * Resumes playback.
   */
  start() {
    this.send({ type: "start" });
  }

  /**
   * Pauses playback.
   */
  pause() {
    this.send({ type: "pause" });
  }

  /**
   * Clears the queue.
   */
  clear() {
    this.flush();
    this.rd = this.wr;
    this.send({ type: "clear" });
  }

  /**
   * Sends a message to the audio thread.
   */
  private send(msg: Signal, transfer: Transferable[] = []) {
    this.port.postMessage(msg, transfer);
  }
}
