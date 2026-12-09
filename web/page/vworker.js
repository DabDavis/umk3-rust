// Vector mode's Web Worker: makes the sprites the game posts (vecPost in
// main.js) with umk3_vworker.wasm and posts each result back as one
// Uint32Array: hash low, hash high, then width, height, texels (none:
// the sprite stays plain).
import init, { make } from './umk3_vworker.js';

const ready = init();
onmessage = async (e) => {
  await ready;
  const { lo, hi, w, h, idx, pal } = e.data;
  let t;
  try {
    t = make(w, h, idx, pal);
  } catch (err) {
    console.warn(`vector worker: ${err}`);
    t = new Uint32Array(0);
  }
  const msg = new Uint32Array(2 + t.length);
  msg[0] = lo;
  msg[1] = hi;
  msg.set(t, 2);
  postMessage(msg, [msg.buffer]);
};
