//! Sound output (cpal): the native DCS board's samples,
//! resampled to the device rate and queued for the output callback.
//!
//! The game runs on its own frame clock, and a sound is heard as late as
//! the queue is long, so it is kept near a short `target`: by playing up
//! to `STEER` faster or slower (clock drift), and dropping the oldest
//! samples past `MAX` targets (fast-forward). Run dry, the callback plays
//! silence until there is a target's worth again, a little more each time.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Seconds of sound to keep queued: at first, and at most.
const TARGET: (f64, f64) = (0.04, 0.12);
const STEER: f64 = 0.005;
const MAX: f64 = 2.5;

#[derive(Default)]
struct Queue {
    q: VecDeque<f32>,
    /// Samples to keep queued.
    target: usize,
    target_max: usize,
    /// Run dry (or just started): silent until `target` is there.
    dry: bool,
}
/// Output gain (the DCS mix peaks well below full scale).
const GAIN: f32 = 2.0;

pub struct Audio {
    _stream: cpal::Stream,
    queue: Arc<Mutex<Queue>>,
    out_rate: f64,
    /// Resampler: position between `prev` and the next input sample.
    phase: f64,
    prev: f32,
}

impl Audio {
    pub fn open() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or("no audio output device")?;
        let config = device.default_output_config().map_err(|e| e.to_string())?;
        let channels = config.channels() as usize;
        let out_rate = config.sample_rate().0 as f64;
        let queue = Arc::new(Mutex::new(Queue { target: (out_rate * TARGET.0) as usize, target_max: (out_rate * TARGET.1) as usize, dry: true, ..Default::default() }));
        let q = queue.clone();
        let err = |e| eprintln!("audio: {e}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                &config.into(),
                move |out: &mut [f32], _| fill(out, channels, &q, |v| v),
                err,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                &config.into(),
                move |out: &mut [i16], _| fill(out, channels, &q, |v| (v * 32767.0) as i16),
                err,
                None,
            ),
            f => return Err(format!("unsupported sample format {f:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Audio { _stream: stream, queue, out_rate, phase: 0.0, prev: 0.0 })
    }

    /// Queue samples produced at `in_rate` Hz (linear interpolation).
    pub fn push(&mut self, samples: &[i16], in_rate: f64) {
        let off = {
            let q = self.queue.lock().unwrap();
            q.q.len() as f64 / q.target as f64 - 1.0
        };
        let step = in_rate / self.out_rate * (1.0 + off.clamp(-1.0, 1.0) * STEER);
        let mut out = Vec::with_capacity((samples.len() as f64 / step) as usize + 2);
        for &s in samples {
            let cur = s as f32 / 32768.0 * GAIN;
            while self.phase < 1.0 {
                out.push(self.prev + (cur - self.prev) * self.phase as f32);
                self.phase += step;
            }
            self.phase -= 1.0;
            self.prev = cur;
        }
        let mut q = self.queue.lock().unwrap();
        q.q.extend(out);
        if q.q.len() as f64 > q.target as f64 * MAX {
            let excess = q.q.len() - q.target;
            q.q.drain(..excess);
        }
    }
}

fn fill<T: Copy>(out: &mut [T], channels: usize, q: &Mutex<Queue>, conv: impl Fn(f32) -> T) {
    let mut q = q.lock().unwrap();
    // (A device taking much at a time: at least that.)
    let n = out.len() / channels;
    q.target = q.target.max(n.min(q.target_max));
    if q.dry && q.q.len() >= q.target {
        q.dry = false;
    } else if !q.dry && q.q.len() < n {
        q.dry = true;
        q.target = (q.target + q.target / 4).min(q.target_max);
    }
    let play = !q.dry || q.q.len() >= n;
    for frame in out.chunks_mut(channels) {
        let v = conv(if play { q.q.pop_front() } else { None }.unwrap_or(0.0).clamp(-1.0, 1.0));
        frame.fill(v);
    }
}
