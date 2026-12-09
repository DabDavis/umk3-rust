// The game's sound (the DCS board's samples at 31250 Hz, from the wasm
// via main.js) resampled to the context's rate. The queue is kept short:
// past MAX seconds (fast-forward, clocks drifting) the oldest half goes;
// run dry, it plays silence.
const IN_RATE = 31250;
const MAX = 0.15;

class Umk3Out extends AudioWorkletProcessor {
  constructor() {
    super();
    this.buf = new Float32Array(1 << 16);
    this.head = 0; // read position (input samples, fractional)
    this.len = 0; // input samples queued from floor(head)
    this.step = IN_RATE / sampleRate;
    this.port.onmessage = ({ data }) => this.push(data);
  }

  push(s) {
    const cap = this.buf.length;
    const max = Math.floor(IN_RATE * MAX);
    if (this.len + s.length > max) {
      const drop = this.len + s.length - (max >> 1);
      const d = Math.min(drop, this.len);
      this.head += d;
      this.len -= d;
      if (this.head >= this.buf.length) this.head -= this.buf.length;
    }
    let w = (Math.floor(this.head) + this.len) % cap;
    for (let i = 0; i < s.length && this.len < cap - 2; i++) {
      this.buf[w] = s[i];
      w = (w + 1) % cap;
      this.len++;
    }
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    const n = out[0].length;
    const cap = this.buf.length;
    for (let i = 0; i < n; i++) {
      let v = 0;
      if (this.len >= 2) {
        const p = Math.floor(this.head), f = this.head - p;
        const a = this.buf[p % cap], b = this.buf[(p + 1) % cap];
        v = a + (b - a) * f;
        this.head += this.step;
        const used = Math.floor(this.head) - p;
        this.len -= used;
        if (this.head >= cap) this.head -= cap;
      }
      v = v > 1 ? 1 : v < -1 ? -1 : v;
      for (const ch of out) ch[i] = v;
    }
    return true;
  }
}

registerProcessor('umk3-out', Umk3Out);
