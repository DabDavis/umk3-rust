// The game's sound (the DCS board's samples at 31250 Hz, from the wasm
// via main.js) resampled to the context's rate. A sound is heard as late as
// the queue is long, so it is kept near `target` samples: by playing up to
// STEER faster or slower (clocks drifting), and dropping the oldest past
// MAX targets (fast-forward). Run dry, it plays silence until there is a
// target's worth again, a little more each time (a busy page); the target
// comes slowly back down.
const IN_RATE = 31250;
const TARGET = [0.04 * IN_RATE, 0.12 * IN_RATE];
const STEER = 0.005;
const MAX = 2.5;

class Umk3Out extends AudioWorkletProcessor {
  constructor() {
    super();
    this.buf = new Float32Array(1 << 16);
    this.head = 0; // read position (input samples, fractional)
    this.len = 0; // input samples queued from floor(head)
    this.step = IN_RATE / sampleRate;
    this.target = TARGET[0];
    this.dry = true;
    this.port.onmessage = ({ data }) => this.push(data);
  }

  push(s) {
    const cap = this.buf.length;
    if (this.len + s.length > this.target * MAX) {
      const d = Math.min(Math.max(0, Math.floor(this.len + s.length - this.target)), this.len);
      this.head += d;
      this.len -= d;
      if (this.head >= cap) this.head -= cap;
    }
    let w = (Math.floor(this.head) + this.len) % cap;
    for (let i = 0; i < s.length && this.len < cap - 2; i++) {
      this.buf[w] = s[i];
      w = (w + 1) % cap;
      this.len++;
    }
    if (this.len >= this.target) this.dry = false;
  }

  process(_inputs, outputs) {
    const out = outputs[0];
    const n = out[0].length;
    const cap = this.buf.length;
    const off = Math.max(-1, Math.min(1, this.len / this.target - 1));
    const step = this.step * (1 + off * STEER);
    // (About 1 ms every 3 s.)
    this.target = Math.max(TARGET[0], this.target - n * 0.0003);
    for (let i = 0; i < n; i++) {
      let v = 0;
      if (!this.dry && this.len < 2) {
        this.dry = true;
        this.target = Math.min(TARGET[1], this.target * 1.25);
      }
      if (!this.dry) {
        const p = Math.floor(this.head), f = this.head - p;
        const a = this.buf[p % cap], b = this.buf[(p + 1) % cap];
        v = a + (b - a) * f;
        this.head += step;
        this.len -= Math.floor(this.head) - p;
        if (this.head >= cap) this.head -= cap;
      }
      v = v > 1 ? 1 : v < -1 ? -1 : v;
      for (const ch of out) ch[i] = v;
    }
    return true;
  }
}

registerProcessor('umk3-out', Umk3Out);
