import { css, html, LitElement } from "lit";
import { customElement } from "lit/decorators.js";

import { QUEUE } from "../../writer";
import { SAMPLE } from "./rate";
import worklet from "./worklet.js?raw";

@customElement("gb-stereo")
export class Stereo extends LitElement {
  /** Audio context. */
  private ctx = new AudioContext({ sampleRate: SAMPLE });

  get playing() {
    return this.ctx.state === "running";
  }

  /**
   * Opens a port to the audio thread's queue.
   */
  async open(): Promise<MessagePort> {
    // Load audio worklet
    const blob = new Blob([worklet], { type: "application/javascript" });
    const url = URL.createObjectURL(blob);
    await this.ctx.audioWorklet.addModule(url);
    URL.revokeObjectURL(url);
    const node = new AudioWorkletNode(this.ctx, "reader", {
      outputChannelCount: [2],
      processorOptions: { size: QUEUE },
    });
    node.connect(this.ctx.destination);
    node.port.onmessage = (event) => {
      console.log(event.data);
    };
    // Connect audio port
    const { port1, port2 } = new MessageChannel();
    node.port.postMessage(port1, [port1]);
    return port2;
  }

  /**
   * Toggles between suspended and running.
   */
  toggle(): Promise<void> {
    if (this.ctx.state !== "running") {
      return this.ctx.resume();
    } else {
      return this.ctx.suspend();
    }
  }

  render() {
    return html`
      <div>
        <span></span>
        <span></span>
        <span></span>
        <span></span>
        <span></span>
        <span></span>
      </div>
    `;
  }

  static styles = css`
    :host {
      display: block;
    }

    div {
      display: inline-flex;
      flex-direction: row;
      gap: 2.5em;
      transform: rotate(-30deg);
    }

    span {
      background: light-dark(
        radial-gradient(ellipse 80% 30% at 50% 15%, #3c3a3e, #0c0b0d),
        radial-gradient(ellipse 80% 30% at 50% 15%, #252428, #0c0b0d)
      );
      border-radius: 1em;
      box-shadow:
        inset 0 3px 4px light-dark(#000000e6, #000000b3),
        inset 0 -3px 4px light-dark(#000000e6, #000000b3),
        inset 2px 0 3px light-dark(#00000099, #00000066),
        inset -2px 0 3px light-dark(#00000099, #00000066),
        0 1px 0 light-dark(#ffffff1a, #ffffff0f);
      height: 10em;
      width: 1em;
    }
  `;
}
