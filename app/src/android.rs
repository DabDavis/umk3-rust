//! Android: the game in an activity (`android/`, the APK), modelled on the
//! EQOA client's.
//!
//! Android loads the game as a library (`libumk3_android.so`: `cargo build
//! -p umk3 --example umk3-android --features android`) and calls
//! [`android_main`] on a thread of its own. The activity,
//! `android/java/.../UmkActivity.java`, is the platform's NativeActivity
//! with a little more: it owns the window winit draws in and hands the game
//! what a desktop's system would, over JNI (`Java_..._native*` below):
//!
//! - every touch, key and controller event: it takes the window's input
//!   queue from the native side, because winit turns every motion event
//!   into a touch, a controller's sticks included. Touches and keys come
//!   here as [`Event`]s, which the window's loop takes (`window.rs`); a
//!   controller's state is kept here and read as gilrs's are elsewhere
//!   ([`pad_raw`]);
//! - the ROM set, picked in Android's own file picker and copied into the
//!   app's files ([`pick_rom`]): kept there for the next start;
//! - where the settings are kept (`$UMK3_CONFIG`, the app's files);
//! - the log: stdout and stderr go to logcat, tag `umk3`.
//!
//! In the back the game waits (the surface is gone: `window.rs`'s
//! `suspended`), except in an online match, which goes on.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};

use crate::input::{DOWN, LEFT, RIGHT, RIGHT_STICK, UP};
use jni::objects::{JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint};
use jni::JNIEnv;
use winit::keyboard::KeyCode;
use winit::platform::android::activity::AndroidApp;

static APP: OnceLock<AndroidApp> = OnceLock::new();
/// Wakes the window's loop: what the activity hands over is taken there.
static WAKER: OnceLock<winit::event_loop::EventLoopProxy<()>> = OnceLock::new();
static EVENTS: Mutex<VecDeque<Event>> = Mutex::new(VecDeque::new());
static PADS: Mutex<Vec<Pad>> = Mutex::new(Vec::new());
/// Bumped at each change of a pad; and as last looked at.
static PADS_GEN: AtomicU64 = AtomicU64::new(0);
static PADS_SEEN: AtomicU64 = AtomicU64::new(0);
static PAUSED: AtomicBool = AtomicBool::new(false);
/// How much of the window's bottom the device's keyboard covers (pixels).
static KEYBOARD: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// The ROM set picked: Some(None) when the player would rather quit.
static ROM: (Mutex<Option<Option<String>>>, Condvar) = (Mutex::new(None), Condvar::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Android's entry: the game, in the activity's window. The run's end ends
/// the activity and the process.
#[unsafe(no_mangle)]
pub fn android_main(app: AndroidApp) {
    let _ = APP.set(app.clone());
    logcat_pipe();
    crate::quiet_panics();
    if std::env::var_os("UMK3_CONFIG").is_none() {
        if let Some(d) = app.internal_data_path() {
            // SAFETY: before any other thread of the game's is started
            unsafe { std::env::set_var("UMK3_CONFIG", d.join("config")) };
        }
    }
    let code = crate::play_android();
    eprintln!("umk3: the run ended ({code:?})");
    if !FATAL.load(Ordering::Relaxed) {
        call("exitGame", "()V", &[]);
    }
    // (The activity finishes on its thread; its callbacks are answered meanwhile.)
    let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while std::time::Instant::now() < end && !FATAL.load(Ordering::Relaxed) {
        app.poll_events(Some(std::time::Duration::from_millis(100)), |_| {});
    }
    // A message for the player: until they close it (the activity ends the process).
    while FATAL.load(Ordering::Relaxed) {
        app.poll_events(Some(std::time::Duration::from_millis(100)), |_| {});
    }
    std::process::exit(0);
}

/// A message is up that ends the game when closed ([`fatal`]).
static FATAL: AtomicBool = AtomicBool::new(false);

/// Says why the game cannot go on, in a box; closing it ends the app.
pub fn fatal(why: &str) {
    FATAL.store(true, Ordering::Relaxed);
    call_text("fatal", Some(why));
}

pub fn set_waker(p: winit::event_loop::EventLoopProxy<()>) {
    let _ = WAKER.set(p);
}

pub fn app() -> AndroidApp {
    APP.get().expect("android_main sets the app").clone()
}

fn wake() {
    if let Some(w) = WAKER.get() {
        let _ = w.send_event(());
    }
}

fn push(e: Event) {
    lock(&EVENTS).push_back(e);
    wake();
}

/// What the activity handed over, for the window's loop.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A finger: phase 0 down, 1 moved, 2 up, 3 cancelled; window pixels.
    Touch { id: u64, phase: u8, at: [f32; 2] },
    /// A keyboard's key (Back comes as Escape), and the character it types.
    Key { key: KeyCode, down: bool, repeat: bool, text: String },
    /// The device's own keyboard: `back` characters taken away, then `text` typed.
    Text { back: u32, text: String },
}

pub fn take() -> Vec<Event> {
    lock(&EVENTS).drain(..).collect()
}

/// The activity is paused (in the back, or behind another).
pub fn hidden() -> bool {
    PAUSED.load(Ordering::Relaxed)
}

// ---- the calls into the activity

fn with_env(method: &str, f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<()>) {
    let Some(app) = APP.get() else { return };
    // SAFETY: the app's JavaVM and activity, held by the framework for the
    // process (the activity reference is never deleted here)
    let r = (|| -> jni::errors::Result<()> {
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }?;
        let mut env = vm.attach_current_thread_permanently()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        let r = f(&mut env, &activity);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        r
    })();
    if let Err(e) = r {
        eprintln!("android: the activity's {method}: {e}");
    }
}

fn call(method: &str, sig: &str, args: &[JValue]) {
    with_env(method, |env, a| env.call_method(a, method, sig, args).map(drop));
}

fn call_text(method: &str, text: Option<&str>) {
    with_env(method, |env, a| {
        let s = match text {
            Some(t) => JObject::from(env.new_string(t)?),
            None => JObject::null(),
        };
        env.call_method(a, method, "(Ljava/lang/String;)V", &[JValue::Object(&s)]).map(drop)
    });
}

/// The ROM set, asked for in the activity's picker (`note`: why it asks
/// again): the files picked, copied into the app's (comma-separated
/// paths), or None when the player would rather quit. Waits for the answer.
pub fn pick_rom(note: Option<&str>) -> Option<String> {
    *lock(&ROM.0) = None;
    call_text("pickRom", note);
    let mut g = lock(&ROM.0);
    loop {
        if let Some(r) = g.take() {
            return r;
        }
        g = ROM.1.wait(g).unwrap_or_else(|e| e.into_inner());
    }
}

/// The device's keyboard up (the lobby takes text), or down.
pub fn want_text(on: bool) {
    call("wantText", "(Z)V", &[JValue::Bool(on as jboolean)]);
}

/// How much of the window's bottom the device's keyboard covers (pixels):
/// the picture is drawn above it.
pub fn keyboard_height() -> u32 {
    KEYBOARD.load(Ordering::Relaxed)
}

/// A web page, in the device's browser.
pub fn open_link(url: &str) {
    call_text("openLink", Some(url));
}

/// Text to the clipboard.
pub fn copy_text(text: &str) {
    call_text("copyText", Some(text));
}

// ---- the log

#[link(name = "log")]
unsafe extern "C" {
    fn __android_log_write(prio: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32;
}

fn logcat(line: &str) {
    let line = std::ffi::CString::new(line.replace('\0', " ")).unwrap_or_default();
    // SAFETY: two NUL-terminated strings, read and not kept
    unsafe {
        __android_log_write(4, c"umk3".as_ptr(), line.as_ptr());
    }
}

/// stdout and stderr into a pipe whose lines go to logcat.
fn logcat_pipe() {
    use std::io::BufRead;
    use std::os::fd::FromRawFd;
    let mut fds = [0; 2];
    // SAFETY: a new pipe; its write end put in place of fds 1 and 2
    unsafe {
        if libc::pipe(fds.as_mut_ptr()) != 0 {
            return;
        }
        libc::dup2(fds[1], 1);
        libc::dup2(fds[1], 2);
        libc::close(fds[1]);
    }
    // SAFETY: the read end, ours alone
    let read = unsafe { std::fs::File::from_raw_fd(fds[0]) };
    let _ = std::thread::Builder::new().name("logcat".into()).spawn(move || {
        for line in std::io::BufReader::new(read).lines() {
            match line {
                Ok(l) => logcat(&l),
                Err(_) => break,
            }
        }
    });
}

// ---- the controllers

struct Pad {
    device: i32,
    /// Buttons held by key events (bits as `input::PAD_NAMES`, 16 on more).
    keys: u32,
    /// The d-pad's keys, as stick bits.
    dpad: u16,
    /// lx, ly, rx, ry, hat x, hat y, lt, rt
    axes: [f32; 8],
}

impl Pad {
    fn raw(&self) -> (u16, u32) {
        let a = &self.axes;
        let mut stick = self.dpad;
        let ways = |x: f32, y: f32| {
            let mut b = 0;
            for (on, bit) in [(x < -0.5, LEFT), (x > 0.5, RIGHT), (y < -0.5, UP), (y > 0.5, DOWN)] {
                if on {
                    b |= bit;
                }
            }
            b
        };
        stick |= ways(a[0], a[1]) | ways(a[4], a[5]);
        stick |= ways(a[2], a[3]) << RIGHT_STICK;
        let mut buttons = self.keys;
        if a[6] > 0.33 {
            buttons |= 1 << 6;
        }
        if a[7] > 0.33 {
            buttons |= 1 << 7;
        }
        (stick, buttons)
    }
}

fn with_pad(device: i32, f: impl FnOnce(&mut Pad)) {
    let mut pads = lock(&PADS);
    let k = match pads.iter().position(|p| p.device == device) {
        Some(k) => k,
        None => {
            pads.push(Pad { device, keys: 0, dpad: 0, axes: [0.0; 8] });
            pads.len() - 1
        }
    };
    f(&mut pads[k]);
    drop(pads);
    PADS_GEN.fetch_add(1, Ordering::Relaxed);
    wake();
}

pub fn pads_any() -> bool {
    !lock(&PADS).is_empty()
}

/// Whether any pad changed since the last call.
pub fn pads_changed() -> bool {
    let g = PADS_GEN.load(Ordering::Relaxed);
    PADS_SEEN.swap(g, Ordering::Relaxed) != g
}

/// Player `n`'s pad (the first two to be pressed): its stick bits and buttons.
pub fn pad_raw(n: usize) -> (u16, u32) {
    lock(&PADS).get(n).map_or((0, 0), Pad::raw)
}

/// A pad's key: its button bit, or its d-pad's stick bit.
fn pad_key(code: i32) -> Option<Result<u32, u16>> {
    Some(match code {
        96 => Ok(0),   // A
        97 => Ok(1),   // B
        99 => Ok(2),   // X
        100 => Ok(3),  // Y
        102 => Ok(4),  // L1
        103 => Ok(5),  // R1
        104 => Ok(6),  // L2
        105 => Ok(7),  // R2
        109 => Ok(8),  // SELECT
        108 => Ok(9),  // START
        106 => Ok(10), // THUMBL
        107 => Ok(11), // THUMBR
        110 => Ok(16), // MODE
        98 => Ok(17),  // C
        101 => Ok(18), // Z
        19 => Err(UP),
        20 => Err(DOWN),
        21 => Err(LEFT),
        22 => Err(RIGHT),
        _ => return None,
    })
}

/// A keyboard's key by Android's code, as winit names it elsewhere.
fn key_code(code: i32) -> Option<KeyCode> {
    use KeyCode::*;
    const LETTERS: [KeyCode; 26] =
        [KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ];
    const DIGITS: [KeyCode; 10] = [Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9];
    const FS: [KeyCode; 12] = [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12];
    Some(match code {
        29..=54 => LETTERS[(code - 29) as usize],
        7..=16 => DIGITS[(code - 7) as usize],
        131..=142 => FS[(code - 131) as usize],
        19 => ArrowUp,
        20 => ArrowDown,
        21 => ArrowLeft,
        22 => ArrowRight,
        61 => Tab,
        62 => Space,
        66 => Enter,
        67 => Backspace,
        111 => Escape,
        59 => ShiftLeft,
        60 => ShiftRight,
        113 => ControlLeft,
        114 => ControlRight,
        55 => Comma,
        56 => Period,
        69 => Minus,
        _ => return None,
    })
}

// ---- what the activity calls (UmkActivity's `native*`)

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativeTouch(_env: JNIEnv, _class: JClass, action: jint, id: jint, x: jfloat, y: jfloat) {
    if (0..=3).contains(&action) {
        push(Event::Touch { id: id as u64, phase: action as u8, at: [x, y] });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativeKey(_env: JNIEnv, _class: JClass, code: jint, unicode: jint, down: jboolean, repeat: jint) {
    let text = char::from_u32(unicode as u32).filter(|c| down != 0 && !c.is_control()).map(String::from).unwrap_or_default();
    match key_code(code) {
        Some(key) => push(Event::Key { key, down: down != 0, repeat: repeat > 0, text }),
        // (A key with no name here that types: as typed.)
        None if !text.is_empty() => push(Event::Text { back: 0, text }),
        None => {}
    }
}

/// What the device's keyboard typed: `back` characters taken away, then `text`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativeText(mut env: JNIEnv, _class: JClass, back: jint, text: JString) {
    let text: String = env.get_string(&text).map(Into::into).unwrap_or_default();
    push(Event::Text { back: back.max(0) as u32, text });
}

/// The device's keyboard covers this much of the window's bottom (pixels).
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativeKeyboard(_env: JNIEnv, _class: JClass, height: jint) {
    KEYBOARD.store(height.max(0) as u32, Ordering::Relaxed);
    wake();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativePadKey(_env: JNIEnv, _class: JClass, device: jint, code: jint, down: jboolean) {
    let Some(k) = pad_key(code) else { return };
    with_pad(device, |p| match (k, down != 0) {
        (Ok(b), true) => p.keys |= 1 << b,
        (Ok(b), false) => p.keys &= !(1 << b),
        (Err(s), true) => p.dpad |= s,
        (Err(s), false) => p.dpad &= !s,
    });
}

#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativePadAxes(
    _env: JNIEnv,
    _class: JClass,
    device: jint,
    lx: jfloat,
    ly: jfloat,
    rx: jfloat,
    ry: jfloat,
    hat_x: jfloat,
    hat_y: jfloat,
    lt: jfloat,
    rt: jfloat,
) {
    with_pad(device, |p| p.axes = [lx, ly, rx, ry, hat_x, hat_y, lt, rt]);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativePadGone(_env: JNIEnv, _class: JClass, device: jint) {
    lock(&PADS).retain(|p| p.device != device);
    PADS_GEN.fetch_add(1, Ordering::Relaxed);
    wake();
}

/// The ROM set picked (comma-separated paths of the app's copies), or null.
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativeRom(mut env: JNIEnv, _class: JClass, paths: JString) {
    let p = if paths.is_null() { None } else { env.get_string(&paths).ok().map(String::from) };
    *lock(&ROM.0) = Some(p);
    ROM.1.notify_all();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_dabdavis_umk3_UmkActivity_nativePaused(_env: JNIEnv, _class: JClass, paused: jboolean) {
    PAUSED.store(paused != 0, Ordering::Relaxed);
    wake();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pad_bits() {
        let mut p = Pad { device: 1, keys: 1 << 3, dpad: LEFT, axes: [0.0; 8] };
        p.axes[1] = 0.9; // left stick down (Android: y grows downward)
        p.axes[2] = -0.8; // right stick left
        p.axes[7] = 0.5; // right trigger
        let (s, b) = p.raw();
        assert_eq!(s, LEFT | DOWN | (LEFT << RIGHT_STICK));
        assert_eq!(b, 1 << 3 | 1 << 7);
    }
}
