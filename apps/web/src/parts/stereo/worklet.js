/// <reference lib="webworker"/>

/** Samples to read between reports. */
const REPORT = 1 << 8;

registerProcessor(
  "reader",
  class extends AudioWorkletProcessor {
    constructor({ processorOptions: { size } }) {
      super();

      // Only play while the emulator is running.
      this.run = false;
      // Wait for enough samples to play without gaps.
      this.wait = true;

      // Use a ring buffer to store samples.
      this.size = size;
      this.buf = {
        lt: new Float32Array(size),
        rt: new Float32Array(size),
      };
      // Count samples read, reported, and written.
      this.rd = 0;
      this.ack = 0;
      this.wr = 0;
      // Retain last valid sample (avoids audio pops).
      this.out = { lt: 0, rt: 0 };

      // Listen for incoming messages from the emulator's port.
      this.port.onmessage = ({ data: port }) => {
        this.emu = port;
        this.emu.onmessage = ({ data: msg }) => {
          switch (msg.type) {
            case "start":
              this.run = true;
              this.wait = true;
              break;
            case "pause":
              this.run = false;
              break;
            case "clear":
              this.rd = this.wr;
              this.wait = true;
              break;
            case "push":
              this.push(msg.data);
              break;
          }
        };
      };
    }

    push(data) {
      for (let i = 0; i < data.length; i += 2) {
        const idx = this.wr++ % this.size;
        this.buf.lt[idx] = data[i];
        this.buf.rt[idx] = data[i + 1];
      }
    }

    process(_, outputs) {
      const [lt, rt] = outputs[0];

      // Stop waiting once half full
      if (this.wr - this.rd >= this.size / 2) this.wait = false;

      for (let i = 0; i < lt.length; i++) {
        // Wait again once empty
        if (this.rd === this.wr) this.wait = true;
        // Dequeue the next sample
        if (this.run && !this.wait) {
          const idx = this.rd++ % this.size;
          this.out.lt = this.buf.lt[idx];
          this.out.rt = this.buf.rt[idx];
        }
        // Use channel values
        lt[i] = this.out.lt;
        rt[i] = this.out.rt;
      }
      // Report samples read
      //
      // The emulator only sends what the queue has room for.
      if (this.rd - this.ack >= REPORT) {
        this.ack = this.rd;
        this.emu.postMessage(this.rd);
      }
      // Slowly decay stale sample
      //
      // This will prevent pops as the volume is adjusted while paused, as samples
      // which would otherwise be reused could have a DC offset. By tending them
      // towards zero, that offset is no longer multiplied as volume is adjusted.
      this.out.lt *= 0.9;
      this.out.rt *= 0.9;

      return true;
    }
  },
);
