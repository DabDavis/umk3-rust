//! UMK3 in the browser: the same machine as the window (umk3-port's
//! rewrites, nothing emulated), compiled to WebAssembly, drawn with wgpu
//! (WebGL2) on the page's canvas.
//!
//! The page (web/page) reads the player's own ROM set and calls [`start`]
//! with its bytes; nothing of the game is on the server. There are no
//! threads here: each animation frame runs the board frames due since the
//! last one (its 54.7 Hz clock against the page's), then draws. Sound
//! goes to the page's AudioWorklet (`umk3Page.sound`), the CMOS to its
//! localStorage (`umk3Page.saveCmos`).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use umk3::gpu::Gpu;
use umk3::{input, listgpu, net};
use umk3_port::native::machine::{Machine, Stop, FRAME_SECONDS, HEIGHT};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, KeyboardEvent};

/// A Start short of credits: a coin held for frames 1..=.0, nothing up to
/// .1 (the credit counted: another coin if still short), Start held up to
/// .2 (page frames); at most AUTO_COINS coins.
const AUTO_COIN: (u32, u32, u32) = (6, 20, 28);
const AUTO_COINS: u32 = 4;

/// Players start with this many credits: put in once a page load, when the
/// game has booted (a new browser's CMOS is restored to factory settings
/// at boot first), board frame CREDITS_AT.
const START_CREDITS: u16 = 30;
const CREDITS_AT: u64 = 1200;

#[wasm_bindgen]
extern "C" {
    /// Samples at the DCS rate (31250 Hz), -1..1.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = sound)]
    fn js_sound(samples: &[f32]);
    /// A line for the page's status.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = status)]
    fn js_status(s: &str);
    /// The game stopped (why).
    #[wasm_bindgen(js_namespace = umk3Page, js_name = stopped)]
    fn js_stopped(s: &str);
    /// The CMOS (little-endian words) to keep.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = saveCmos)]
    fn js_save_cmos(d: &[u8]);
    /// A vector job to the Web Worker (false: there is none).
    #[wasm_bindgen(js_namespace = umk3Page, js_name = vecPost)]
    fn js_vec_post(lo: u32, hi: u32, w: u32, h: u32, idx: &[u16], pal: &[u8]) -> bool;
    /// One result from the worker: hash low, high, then width, height,
    /// texels (nothing more: none); empty when there is none.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = vecTake)]
    fn js_vec_take() -> Vec<u32>;
    /// The two players' gamepads, as the page reads them: each the stick's
    /// control bits, then the buttons held.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = padBits)]
    fn js_pad_bits() -> Vec<u32>;
    /// The controls kept in this browser (empty: none), and to keep.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = loadControls)]
    fn js_load_controls() -> String;
    #[wasm_bindgen(js_namespace = umk3Page, js_name = saveControls)]
    fn js_save_controls(text: &str);
    /// The menu's Online: the lobby.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = saveWide)]
    fn js_save_wide(on: bool);
    /// The CPU's difficulty kept in this browser (-1 to 1), and to keep.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = loadDifficulty)]
    fn js_load_difficulty() -> i32;
    #[wasm_bindgen(js_namespace = umk3Page, js_name = saveDifficulty)]
    fn js_save_difficulty(v: i32);

    #[wasm_bindgen(js_namespace = umk3Page, js_name = netOpen)]
    fn js_net_open();
    /// What the lobby wants sent or done ([`umk3::lobby`]).
    #[wasm_bindgen(js_namespace = umk3Page, js_name = lobbyDo)]
    fn js_lobby_do(json: &str);
    /// The online match is over: the side that won (-1: neither).
    #[wasm_bindgen(js_namespace = umk3Page, js_name = netOver)]
    fn js_net_over(won: i32);
    /// A packet for the other player.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = netSend)]
    fn js_net_send(p: &[u8]);
    /// The online match ended by itself (why).
    #[wasm_bindgen(js_namespace = umk3Page, js_name = netEnded)]
    fn js_net_ended(why: &str);
    /// The worker has failed.
    #[wasm_bindgen(js_namespace = umk3Page, js_name = vecBroken)]
    fn js_vec_broken() -> bool;
}

/// Vector jobs made by the page's Web Workers; here, one per frame, if they
/// cannot be had (or has failed).
#[derive(Default)]
struct WorkerMaker {
    inline: umk3::vecmode::Inline,
    /// Jobs sent and not back, kept to make here if the worker fails.
    out: HashMap<u64, umk3::vecmode::Job>,
}

impl umk3::vecmode::Maker for WorkerMaker {
    fn send(&mut self, j: umk3::vecmode::Job) {
        let pal: Vec<u8> = j.pal.iter().flatten().copied().collect();
        if js_vec_post(j.hash as u32, (j.hash >> 32) as u32, j.w, j.h, &j.idx, &pal) {
            self.out.insert(j.hash, j);
        } else {
            self.inline.send(j);
        }
    }

    fn take(&mut self) -> Vec<(u64, Option<umk3::vecmode::HdTexels>)> {
        let mut got = Vec::new();
        loop {
            let r = js_vec_take();
            if r.len() < 2 {
                break;
            }
            let hash = r[0] as u64 | (r[1] as u64) << 32;
            self.out.remove(&hash);
            let t = (r.len() >= 4 && r.len() == 4 + (r[2] * r[3]) as usize).then(|| umk3::vecmode::HdTexels { w: r[2], h: r[3], px: r[4..].to_vec() });
            got.push((hash, t));
        }
        if js_vec_broken() {
            for (_, j) in self.out.drain() {
                self.inline.send(j);
            }
        }
        got.extend(self.inline.take());
        got
    }
}

/// Output gain (the DCS mix peaks well below full scale), as the window's.
const GAIN: f32 = 2.0;
/// Board frames run at most per animation frame (a slow machine falls behind
/// rather than stalling the page).
const MAX_STEPS: u32 = 4;
/// Frames that go by inside one rewrite before the page gives up on it: a
/// wait for a key would never end here, the keys only change between tasks.
const MAX_INNER: u32 = 20_000;
/// Frames inside one rewrite before a button is pressed for the player (2.7 s).
const PRESS_AFTER: u32 = 150;

#[wasm_bindgen(start)]
fn init() {
    std::panic::set_hook(Box::new(|i| {
        let p = i.payload();
        let msg = p.downcast_ref::<&str>().copied().or(p.downcast_ref::<String>().map(String::as_str)).unwrap_or("");
        if msg != "stopped" && !msg.starts_with("wide pass") {
            web_sys::console::error_1(&format!("panic: {i}").into());
        }
    }));
}

/// Starts the game on the canvas `#umk3` from the ROM set (`zip`, and
/// `zip2` for a split set's parent), the kept CMOS if any, 16:9 shown if `wide`
/// (the picture is always made 16:9; the options show its 4:3 middle),
/// with the level editor's `patch` (its text) if given.
#[wasm_bindgen]
pub fn start(zip: Vec<u8>, zip2: Option<Vec<u8>>, cmos: Option<Vec<u8>>, wide: bool, exact: bool, patch: Option<String>) -> Result<(), String> {
    let mut zips: Vec<&[u8]> = vec![&zip];
    if let Some(z) = &zip2 {
        zips.push(z);
    }
    let mut roms = umk3::roms::from_zips(&zips)?;
    if let Some(p) = patch.as_deref().filter(|p| !p.trim().is_empty()) {
        let n = umk3_port::native::level::apply_patch(&mut roms.prog, p).map_err(|e| format!("your custom level: {e}"))?;
        js_status(&format!("with your custom level ({n} words)"));
    }
    if roms.snd.is_none() {
        js_status("the set has no sound ROMs: silent");
    }
    drop(zip2);
    drop(zip);
    // 16:9 with the board's pixel shape (as `--wide`).
    let margin = ((400.0 * (16.0 / 9.0) / (4.0 / 3.0) - 400.0) / 2.0f64).round() as usize;
    WIDE.with(|w| w.set(wide));
    let mut machine = umk3::machine(roms, margin, cmos.as_deref());
    machine.board.lists = true;
    machine.board.early = true;
    machine.board.menu.online_here = true;
    let ports = Rc::new(RefCell::new(input::Latch::default()));
    let inner = Rc::new(Cell::new(0u32));
    {
        let (ports, inner) = (ports.clone(), inner.clone());
        machine.board.on_inner_frame = Some(Box::new(move |b| {
            let n = inner.get() + 1;
            inner.set(n);
            let [mut a, c, d] = ports.borrow_mut().take();
            // The boot check's "any button to continue" (a new browser's
            // blank CMOS) waits inside one frame, where no key can come:
            // after PRESS_AFTER frames there, P1 HP is pressed for it.
            if n > PRESS_AFTER && (n / 8) % 2 == 1 {
                a &= !input::HP;
            }
            (b.ports[0], b.ports[1], b.ports[3]) = (a, c, d);
            n < MAX_INNER
        }));
    }
    let pw = 400 + 2 * margin;
    let win = web_sys::window().ok_or("no window")?;
    let canvas: HtmlCanvasElement = win.document().and_then(|d| d.get_element_by_id("umk3")).and_then(|e| e.dyn_into().ok()).ok_or("no canvas #umk3")?;
    let saved = machine.board.cmos.clone();
    let game = Rc::new(RefCell::new(Game {
        machine,
        net: None,
        lobby: umk3::lobby::Lobby::new(pw),
        lobby_up: false,
        hud: Default::default(),
        lobby_at: 0.0,
        nav: (0, 0.0),
        ports,
        inner,
        pw,
        canvas: canvas.clone(),
        gpu: None,
        keys: HashSet::new(),
        pads: [(0, 0); 2],
        controls: input::Controls::from_text(&js_load_controls()),
        paused: false,
        start_held: [false; 2],
        auto_coin: [(0, 0); 2],
        rgba: vec![0; pw * HEIGHT * 4],
        prep: {
            let mut p = listgpu::Prep::default();
            p.vector = Some(umk3::vecmode::VecMode::with_maker(None, Some(Box::new(WorkerMaker::default()))));
            p
        },
        use_list: !exact,
        vector: false,
        last: now(),
        acc: 0.0,
        list_at: now(),
        stopped: false,
        saved,
        pcm: Vec::new(),
        count: 0,
    }));
    GAME.with(|g| *g.borrow_mut() = Some(game.clone()));
    // The keys, by their code; the page's own keys (Tab, arrows: focus and
    // scrolling) are kept from the browser while the game has them.
    for (ev, down) in [("keydown", true), ("keyup", false)] {
        let g = game.clone();
        let f = Closure::<dyn FnMut(KeyboardEvent)>::own_assert_unwind_safe(move |e: KeyboardEvent| {
            let code = e.code();
            // A key let go is let go, whatever else is held or is up: the
            // game would hold it down until it is pressed again. (A Mac
            // tells of no releases while Cmd is held: all go with it.)
            if !down {
                let mut g = g.borrow_mut();
                if code.starts_with("Meta") {
                    g.keys.clear();
                }
                g.keys.remove(&code);
                g.keys_changed();
            }
            if e.ctrl_key() || e.meta_key() || e.alt_key() {
                return;
            }
            if !matches!(code.as_str(), "F5" | "F11" | "F12") {
                e.prevent_default();
            }
            let mut g = g.borrow_mut();
            // The lobby's, while it is up.
            if g.lobby.open && !matches!(code.as_str(), "F4" | "F7" | "F8" | "F9") {
                if down {
                    g.lobby.key(&code, &e.key());
                    g.lobby_done();
                }
                return;
            }
            if down {
                if code == "F9" && !e.repeat() {
                    g.use_list = !g.use_list;
                }
                if code == "F7" && !e.repeat() {
                    FILTER.with(|f| f.set((f.get() + 1) % 3));
                }
                if code == "F8" && !e.repeat() {
                    g.vector = !g.vector;
                }
                if !e.repeat() {
                    g.bind_key(&code);
                }
                g.keys.insert(code);
                g.keys_changed();
            }
        });
        win.add_event_listener_with_callback(ev, f.as_ref().unchecked_ref()).map_err(|_| "listener")?;
        f.forget();
    }
    {
        // Keys held as the page lost focus never see their release.
        let g = game.clone();
        let f = Closure::<dyn FnMut()>::own_assert_unwind_safe(move || {
            let mut g = g.borrow_mut();
            g.keys.clear();
            g.keys_changed();
        });
        win.add_event_listener_with_callback("blur", f.as_ref().unchecked_ref()).map_err(|_| "listener")?;
        f.forget();
    }
    wasm_bindgen_futures::spawn_local(async move {
        let size = canvas_size(&canvas);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        match Gpu::new(instance, wgpu::SurfaceTarget::Canvas(canvas), size, pw as u32, None).await {
            Ok(g) => {
                js_status(&format!("graphics: {}", g.adapter_name()));
                {
                    let mut gm = game.borrow_mut();
                    gm.gpu = Some((g, size));
                    gm.last = now();
                    gm.list_at = gm.last;
                }
                animate(game);
            }
            Err(e) => js_stopped(&format!("graphics: {e}")),
        }
    });
    Ok(())
}

/// The canvas's size in device pixels (its CSS size by the pixel ratio),
/// given to its drawing buffer.
fn canvas_size(c: &HtmlCanvasElement) -> (u32, u32) {
    let dpr = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio());
    let (w, h) = (((c.client_width() as f64) * dpr).round().max(1.0) as u32, ((c.client_height() as f64) * dpr).round().max(1.0) as u32);
    if c.width() != w || c.height() != h {
        c.set_width(w);
        c.set_height(h);
    }
    (w, h)
}

/// Runs [`Game::frame`] on every animation frame.
fn animate(game: Rc<RefCell<Game>>) {
    let cb: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
    let cb2 = cb.clone();
    *cb.borrow_mut() = Some(Closure::<dyn FnMut(f64)>::own_assert_unwind_safe(move |_t: f64| {
        game.borrow_mut().frame();
        if let (Some(w), Some(f)) = (web_sys::window(), cb2.borrow().as_ref()) {
            let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
        }
    }));
    let first = cb.borrow();
    if let (Some(w), Some(f)) = (web_sys::window(), first.as_ref()) {
        let _ = w.request_animation_frame(f.as_ref().unchecked_ref());
    }
}

thread_local! {
    /// The picture filter (F7): off, soft, CRT.
    static FILTER: Cell<u8> = const { Cell::new(2) };
    /// Wide screen shown (else the picture's 4:3 middle).
    static WIDE: Cell<bool> = const { Cell::new(true) };
    /// The CPU's difficulty (None: not yet read from the browser).
    static DIFFICULTY: Cell<Option<i8>> = const { Cell::new(None) };
    /// Board frames so far (for the page's checks).
    static FRAMES: Cell<f64> = const { Cell::new(0.0) };
    /// Time spent (ms) since the last perf(): board frames run, list
    /// prepared and uploaded, CPU picture made and uploaded, drawn; and the
    /// animation frames and board frames counted.
    static PERF: Cell<[f64; 6]> = const { Cell::new([0.0; 6]) };
}

fn perf_add(i: usize, v: f64) {
    PERF.with(|p| {
        let mut a = p.get();
        a[i] += v;
        p.set(a);
    });
}

/// Where the time went since the last call (the page's checks): ms per
/// board frame for the board, list, CPU picture; ms per animation frame
/// for the draw; and the counts.
#[wasm_bindgen]
pub fn perf() -> String {
    let a = PERF.with(|p| p.replace([0.0; 6]));
    let (af, bf) = (a[4].max(1.0), a[5].max(1.0));
    format!(
        "{{\"board\":{:.2},\"list\":{:.2},\"cpu_pic\":{:.2},\"draw\":{:.2},\"anim_frames\":{},\"board_frames\":{}}}",
        a[0] / bf, a[1] / bf, a[2] / bf, a[3] / af, a[4], a[5]
    )
}

/// Board frames run so far (the page's own checks).
#[wasm_bindgen]
pub fn frames() -> f64 {
    FRAMES.with(|f| f.get())
}

fn now() -> f64 {
    web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.now())
}

thread_local! {
    static GAME: RefCell<Option<Rc<RefCell<Game>>>> = const { RefCell::new(None) };
}

fn with_game<R>(f: impl FnOnce(&mut Game) -> R) -> Option<R> {
    let g = GAME.with(|g| g.borrow().clone())?;
    let mut g = g.borrow_mut();
    Some(f(&mut g))
}

/// The page has something over the game, or no more: the keys held are let
/// go, and the game waits (an online match does not).
#[wasm_bindgen]
pub fn pause(on: bool) {
    with_game(|g| {
        g.paused = on;
        g.keys.clear();
        g.keys_changed();
    });
}

/// What a report says of the game: a line each.
#[wasm_bindgen]
pub fn report_state() -> String {
    let t = with_game(|g| {
        let b = &g.machine.board;
        let w = |a: u32| b.ram[((a - 0x0100_0000) >> 4) as usize];
        format!(
            "frame {}, state {:X}h, mode {}, stage {:X}h, round {}\nfighters {:X}h {:X}h, health {:X}h {:X}h, sides {} {}\npicture {} wide, filter {}, vector {}, list {}, {}\npractice {}, stopped {}\n{}",
            b.frames,
            b.game_state(),
            w(0x0106_2FF0),
            w(0x0106_2260),
            w(0x0106_2290),
            w(0x0106_0A30),
            w(0x0106_15E0),
            w(0x0106_0A60),
            w(0x0106_1610),
            w(0x0106_09A0),
            w(0x0106_1550),
            g.pw,
            FILTER.with(|f| f.get()),
            g.vector,
            g.use_list,
            g.gpu.as_ref().map_or("no gpu".to_string(), |g| g.0.adapter_name().to_string()),
            b.menu.practice,
            g.stopped,
            g.controls.text(),
        )
    });
    let net = net_stats();
    t.map(|t| if net.is_empty() { t } else { format!("{t}online {net}\n") }).unwrap_or_default()
}

/// An online match: [`Game::machine`] is its machine meanwhile.
struct Net {
    /// The player's own machine, waiting.
    parked: Machine,
    side: usize,
    /// On its way to the mode select; then the session.
    boot: net::Boot,
    session: Option<net::Session>,
    /// Watching: someone else's match, and its tape until it is up.
    watching: bool,
    watch: Option<net::Watch>,
    tape: Vec<Vec<u8>>,
    /// When it was over (ms): the last packets go on a little.
    over: Option<f64>,
    dcs: Option<Box<umk3_port::native::dcs::Dcs>>,
}

/// Time (ms) the packets go on after the end, for the other side to get there.
const OVER_MS: f64 = 1200.0;

/// Time (ms) an animation frame gives to bringing a match's machine up.
const BOOT_MS: f64 = 12.0;

/// Everything stops (the game's sound_send 0).
fn hush(d: &mut umk3_port::native::dcs::Dcs) {
    d.write_latch(0);
    d.write_latch(0);
}

/// What two players' games must have the same.
#[wasm_bindgen]
pub fn net_id() -> String {
    with_game(|g| {
        let m = g.net.as_ref().map_or(&g.machine, |n| &n.parked);
        net::id(&m.board.rom)
    })
    .unwrap_or_default()
}

/// Starts an online match as player `side` (0, 1; in teams to 3), or watches one; all
/// give the same `seed` and `mode` (0 one on one, 1 two on two, 2 teams).
/// `here`: a bit for each place with a player (in teams one may be empty:
/// its mate plays both fighters).
#[wasm_bindgen]
pub fn net_start(side: u32, seed: u32, mode: u32, watching: bool, here: u32) {
    with_game(|g| {
        g.net_stop();
        g.lobby.open = false;
        let mut m = g.machine.board.lend();
        let dcs = g.machine.board.sound.dcs.take();
        let mut boot = net::Boot::new(&mut m, seed, mode);
        boot.seats(&[0, 1, 2, 3].map(|i| here >> i & 1 != 0));
        std::mem::swap(&mut m, &mut g.machine);
        g.net = Some(Net { parked: m, side: side as usize & 3, boot, session: None, watching, watch: None, tape: vec![], over: None, dcs });
        g.keys_changed();
    });
}

/// A packet from the other player, or a piece of the tape.
#[wasm_bindgen]
pub fn net_receive(p: &[u8]) {
    with_game(|g| {
        let Some(n) = g.net.as_mut() else { return };
        if let Some(w) = n.watch.as_mut() {
            w.receive(p);
        } else if n.watching {
            n.tape.push(p.to_vec());
        } else if let Some(s) = n.session.as_mut() {
            s.receive(p, now());
        }
    });
}

/// No more of the tape will come.
#[wasm_bindgen]
pub fn net_finish() {
    with_game(|g| {
        if let Some(w) = g.net.as_mut().and_then(|n| n.watch.as_mut()) {
            w.finish();
        }
    });
}

/// The lobby over the game, for a player's kept name and face, on the way
/// to room `code` if given.
#[wasm_bindgen]
pub fn lobby_open(name: &str, face: i32, code: &str) {
    with_game(|g| {
        if g.lobby.bare() {
            // (Both ROMs are there: the graphics are lent only to a match.)
            let b = &g.machine.board;
            g.lobby.dress(&b.rom, &b.gfx);
        }
        g.lobby.now = now();
        g.lobby.open(name, face, code);
        g.lobby_up = true;
        g.keys.clear();
        g.nav = (!0, 0.0);
        g.keys_changed();
        g.lobby_done();
    });
}

#[wasm_bindgen]
pub fn lobby_is_open() -> bool {
    with_game(|g| g.lobby.open).unwrap_or(false)
}

/// What is new: read by this player up to entry `seen` (under 0: a new
/// player), and the site's copy of it ("": none yet).
#[wasm_bindgen]
pub fn news(seen: i32, live: &str) {
    with_game(|g| {
        if live.is_empty() {
            g.lobby.news_seen(seen);
        } else {
            g.lobby.news_live(live, false);
        }
    });
}

#[wasm_bindgen]
pub fn news_own() -> i32 {
    umk3::lobby::Lobby::news_own()
}

/// The server is there (or no longer).
#[wasm_bindgen]
pub fn lobby_connected(on: bool) {
    with_game(|g| {
        g.lobby.connected(on);
        g.lobby_done();
    });
}

/// A message from the server.
#[wasm_bindgen]
pub fn lobby_message(text: &str) {
    with_game(|g| {
        g.lobby.now = now();
        g.lobby.message(text);
        g.lobby_done();
    });
}

/// A note in the lobby's footer.
#[wasm_bindgen]
pub fn lobby_say(text: &str, bad: bool) {
    with_game(|g| {
        g.lobby.now = now();
        g.lobby.say(text, bad);
    });
}

/// The pointer (the page's coordinates) over the lobby; its wheel.
#[wasm_bindgen]
pub fn lobby_point(x: f64, y: f64, pressed: bool, wheel: i32) {
    with_game(|g| {
        if !g.lobby.open {
            return;
        }
        // (Where Gpu::draw puts the picture.)
        let (w, h) = (g.canvas.client_width() as f64, g.canvas.client_height() as f64);
        let aspect = 4.0 / 3.0 * g.pw as f64 / 400.0;
        let (vw, vh) = if w > h * aspect { (h * aspect, h) } else { (w, w / aspect) };
        let (lx, ly) = ((x - (w - vw) / 2.0) / vw * g.pw as f64, (y - (h - vh) / 2.0) / vh * HEIGHT as f64);
        g.lobby.point(lx, ly, pressed, wheel);
        g.lobby_done();
    });
}

/// Ends the online match: the player's own game again.
#[wasm_bindgen]
pub fn net_end() {
    with_game(|g| g.net_stop());
}

/// How the match goes (JSON; empty: none).
#[wasm_bindgen]
pub fn net_stats() -> String {
    with_game(|g| {
        let Some(n) = g.net.as_ref() else { return String::new() };
        let mut s = n.session.as_ref().map(|s| s.stats).unwrap_or_default();
        let behind = n.watch.as_ref().map_or(-1, |w| w.behind() as i64);
        if let Some(w) = &n.watch {
            s.frame = w.frame();
        }
        format!(
            "{{\"frame\":{},\"ping\":{:.1},\"delay\":{},\"rollbacks\":{},\"again\":{},\"again_max\":{},\"waited\":{},\"agreed\":{},\"behind\":{behind},\"driving\":{},\"state\":{}}}",
            s.frame, s.ping, s.delay, s.rollbacks, s.again, s.again_max, s.waited, s.agreed, n.session.as_ref().is_some_and(|s| s.driving()), g.machine.board.game_state()
        )
    })
    .unwrap_or_default()
}

struct Game {
    machine: Machine,
    net: Option<Net>,
    lobby: umk3::lobby::Lobby,
    /// It was open when last looked at.
    lobby_up: bool,
    /// Practice's controls and history.
    hud: umk3::hud::Hud,
    /// When its picture was last drawn (ms).
    lobby_at: f64,
    /// The pads' directions and buttons as it last saw them, and when a
    /// direction held counts again (ms).
    nav: (u32, f64),
    /// Input ports 0, 1 and 3 for the next frame (also read inside rewrites).
    ports: Rc<RefCell<input::Latch>>,
    /// Frames gone by inside the current run_frame.
    inner: Rc<Cell<u32>>,
    pw: usize,
    canvas: HtmlCanvasElement,
    /// Made asynchronously (the browser's adapter and device are promises),
    /// with the surface's size as last configured.
    gpu: Option<(Gpu, (u32, u32))>,
    /// Held keys by code (KeyboardEvent.code).
    keys: HashSet<String>,
    /// The gamepads, as the page last read them: stick, buttons.
    pads: [(u16, u32); 2],
    controls: input::Controls,
    /// The page has something over the game (a report being written).
    paused: bool,
    /// Each player's Start held, and the coins dropped for a Start short of
    /// credits: page frames since the last one (0: none), and how many.
    start_held: [bool; 2],
    auto_coin: [(u32, u32); 2],
    rgba: Vec<u8>,
    prep: listgpu::Prep,
    use_list: bool,
    /// Vector mode (F8): sprites made smooth as they are first seen.
    vector: bool,
    /// The page's clock (ms) at the last animation frame, and board time owed (s).
    last: f64,
    acc: f64,
    /// When the last list came (ms): sprites are drawn part way to the next.
    list_at: f64,
    stopped: bool,
    /// The CMOS as last kept.
    saved: Vec<u16>,
    pcm: Vec<f32>,
    /// Board frames run (the CMOS is looked at every 274: five seconds).
    count: u64,
}

impl Game {
    /// The online match, if any, is over.
    fn net_stop(&mut self) {
        let Some(n) = self.net.take() else { return };
        let ended = std::mem::replace(&mut self.machine, n.parked);
        let board = &mut self.machine.board;
        board.take_back(ended.board);
        board.sound.dcs = n.session.and_then(|s| s.dcs).or(n.watch.and_then(|mut w| w.dcs().take())).or(n.dcs);
        // (What the match left on.)
        if let Some(d) = board.sound.dcs.as_mut() {
            hush(d);
        }
        board.menu.redraw = true;
        self.keys_changed();
    }

    /// One board frame of the online match: whether one went by, or why
    /// the match is over.
    fn net_step(&mut self) -> Result<bool, String> {
        let Some(n) = self.net.as_mut() else { return Ok(false) };
        let stopped = |e: Stop| format!("The match stopped: {e:?}");
        if n.over.is_some() {
            return Ok(false);
        }
        if let Some(w) = n.watch.as_mut() {
            if w.torn {
                return Err("The fight being watched broke off.".into());
            }
            let until = now() + BOOT_MS;
            let r = w.step(&mut self.machine, || now() < until).map_err(stopped)?;
            if let net::Step::Over(won) = r {
                n.over = Some(now());
                js_net_over(won);
            }
            return Ok(matches!(r, net::Step::Ran));
        }
        let Some(s) = n.session.as_mut() else { return Ok(false) };
        let ports = &self.ports;
        let mut read = || {
            let [a, b, c] = ports.borrow_mut().take();
            (!a & 0x7f) | (!b & 7) << 7 | if c & 4 == 0 { input::START } else { 0 }
        };
        let r = s.step(&mut self.machine, now(), &mut read).map_err(stopped)?;
        js_net_send(&s.packet());
        if let Some(f) = s.desync {
            web_sys::console::error_1(&format!("online: out of step at frame {f}").into());
            return Err("The two games fell out of step.".into());
        }
        // (Player 1's side sends what those who watch need.)
        let over = matches!(r, net::Step::Over(_));
        while n.side == 0 {
            let Some(t) = s.tape(over) else { break };
            js_net_send(&t);
        }
        if let net::Step::Over(won) = r {
            n.over = Some(now());
            js_net_over(won);
        }
        Ok(matches!(r, net::Step::Ran))
    }

    /// What the lobby wants of the page and the game's sounds.
    fn lobby_done(&mut self) {
        for j in self.lobby.out.drain(..) {
            js_lobby_do(&j);
        }
        // (A match's machine has no menu to play them.)
        let beeps = std::mem::take(&mut self.lobby.beeps);
        if self.net.is_none() && self.machine.board.game_state() == 0x14 {
            self.machine.board.menu.beeps.extend(beeps);
        }
        if !self.lobby.open && std::mem::take(&mut self.lobby_up) && self.net.is_none() {
            // The game has the controls again; what is held was for the lobby.
            self.machine.board.menu.captured();
            self.keys_changed();
        }
    }

    /// The lobby's controls: either pad, and the picture.
    fn lobby_frame(&mut self, t: f64) {
        use umk3::lobby::Press;
        const SETTLED: f64 = 400.0;
        const AGAIN: f64 = 100.0;
        let dirs = (self.pads[0].0 | self.pads[1].0) as u32 & 15;
        let b = self.pads[0].1 | self.pads[1].1;
        // (The standard layout's: A, B, X, Y, Select, Start.)
        let buttons = [(0, Press::Go), (9, Press::Go), (1, Press::Back), (2, Press::Chat), (3, Press::Players), (8, Press::Players)];
        let held = dirs | b << 4;
        let mut new = held & !self.nav.0;
        if new & 15 != 0 {
            self.nav.1 = t + SETTLED;
        } else if dirs != 0 && t > self.nav.1 {
            new |= dirs;
            self.nav.1 = t + AGAIN;
        }
        self.nav.0 = held;
        for (i, p) in [Press::Up, Press::Down, Press::Left, Press::Right].into_iter().enumerate() {
            if new >> i & 1 != 0 {
                self.lobby.press(p);
            }
        }
        for (i, p) in buttons {
            if new >> 4 >> i & 1 != 0 && self.lobby.open {
                self.lobby.press(p);
            }
        }
        self.lobby_done();
        if !self.lobby.open {
            return;
        }
        // (About 30 pictures a second: it hardly moves.)
        if t - self.lobby_at >= 30.0 {
            self.lobby_at = t;
            if let Some((g, _)) = self.gpu.as_mut() {
                g.upload(self.lobby.picture(t));
            }
        }
    }

    /// The menu's wait for a key to give to a control.
    fn bind_key(&mut self, code: &str) {
        let Some(slot) = self.machine.board.menu.capture else { return };
        if code == "Escape" {
            self.machine.board.menu.captured();
        } else if !input::Controls::is_pad(slot) && self.controls.set_key(slot, code) {
            self.bound();
        }
    }

    /// The controls changed.
    fn bound(&mut self) {
        js_save_controls(&self.controls.text());
        let menu = &mut self.machine.board.menu;
        menu.set_binds(self.controls.names());
        if menu.capture.is_some() {
            menu.captured();
        }
    }

    fn keys_changed(&mut self) {
        let (keys, controls) = (&self.keys, &self.controls);
        let pads = [0, 1].map(|p| self.pads[p].0 & input::STICK | controls.pad_bits(p, self.pads[p].1));
        let held = [0, 1].map(|p| controls.key_bits(p, |k| keys.contains(k)));
        if self.machine.board.menu.capture.is_some() {
            self.ports.borrow_mut().set([0xffff; 3]);
            return;
        }
        if self.lobby.open || self.net.as_ref().is_some_and(|n| n.watching) {
            self.ports.borrow_mut().set([0xffff; 3]);
            return;
        }
        if self.net.is_some() {
            // Online one plays: player 1's keys, or any pad.
            let b = held[0] | pads[0] | pads[1];
            self.auto_coin = [(0, 0); 2];
            self.ports.borrow_mut().set(input::ports(b, 0, false, false));
            return;
        }
        let mut bits = [held[0] | pads[0], held[1] | pads[1]];
        // Practice: a right stick moves the other side.
        let menu = &self.machine.board.menu;
        if menu.practice && menu.fighting {
            bits[menu.side() ^ 1] |= (self.pads[0].0 | self.pads[1].0) >> input::RIGHT_STICK & input::STICK;
        }
        // Start without the credits a start costs: coins first, one at a
        // time until there are enough (players did not know a pad's Select
        // drops one), then Start.
        let cmos = &self.machine.board.cmos;
        let byte = |a: u32| cmos.get(((a - 0x0140_0000) >> 4) as usize).map_or(0, |w| (w & 0xff) as u32);
        // An adjustment: four bytes from 1408000h + n * 40h.
        let adj = |n: u32| (0..4).fold(0, |v, i| v << 8 | byte(0x0140_8000 + n * 0x40 + i * 0x10));
        let short = adj(0x12) == 0 && byte(0x0140_1AA0) < adj(0x0B).clamp(1, 9);
        for (n, b) in bits.iter_mut().enumerate() {
            let start = *b & input::START != 0;
            if start && !self.start_held[n] && self.auto_coin[n].0 == 0 && short {
                self.auto_coin[n] = (1, 1);
            }
            self.start_held[n] = start;
            let (t, coins) = self.auto_coin[n];
            if t == 0 {
                continue;
            }
            *b &= !input::START;
            if t <= AUTO_COIN.0 {
                *b |= input::COIN;
            } else if t == AUTO_COIN.1 && short && coins < AUTO_COINS {
                self.auto_coin[n] = (1, coins + 1);
                *b |= input::COIN;
            } else if t > AUTO_COIN.1 && t <= AUTO_COIN.2 {
                *b |= input::START;
            } else if t > AUTO_COIN.2 {
                self.auto_coin[n] = (0, 0);
            }
        }
        let p = input::ports(bits[0], bits[1], false, self.keys.contains("F4"));
        self.ports.borrow_mut().set(p);
    }

    /// Runs the board frames due, then draws.
    fn frame(&mut self) {
        if self.gpu.is_none() {
            return;
        }
        let v = js_pad_bits();
        let at = |i: usize| v.get(i).copied().unwrap_or(0);
        let pads = [(at(0) as u16, at(1)), (at(2) as u16, at(3))];
        // The menu's wait for a button to give to a control.
        let new = (pads[0].1 & !self.pads[0].1) | (pads[1].1 & !self.pads[1].1);
        if let Some(slot) = self.machine.board.menu.capture.filter(|_| new != 0) {
            if self.controls.set_button(slot, new.trailing_zeros()) {
                self.bound();
            }
        }
        // (While a coin goes in, each frame steps it on.)
        for t in self.auto_coin.iter_mut().filter(|t| t.0 > 0) {
            t.0 += 1;
        }
        if pads != self.pads || self.auto_coin.iter().any(|t| t.0 > 0) {
            self.pads = pads;
            self.keys_changed();
        }
        let Some((g, size)) = self.gpu.as_mut() else { return };
        let s = canvas_size(&self.canvas);
        if s != *size {
            *size = s;
            g.resize(s.0, s.1);
        }
        let t = now();
        let dt = ((t - self.last) / 1000.0).clamp(0.0, 0.1);
        self.last = t;
        let fast = self.keys.contains("Tab") && self.net.is_none();
        let mut steps = if fast {
            self.acc = 0.0;
            8
        } else {
            self.acc += dt;
            let n = (self.acc / FRAME_SECONDS) as u32;
            self.acc -= n as f64 * FRAME_SECONDS;
            if n > MAX_STEPS {
                self.acc = 0.0;
            }
            n.min(MAX_STEPS)
        };
        if self.paused && self.net.is_none() {
            steps = 0;
        }
        // (Its last packets have gone.)
        if self.net.as_ref().and_then(|n| n.over).is_some_and(|at| t - at > OVER_MS) {
            self.net_stop();
        }
        if let Some(n) = self.net.as_mut().filter(|n| n.over.is_some()) {
            if let Some(s) = n.session.as_ref() {
                js_net_send(&s.packet());
            }
            steps = 0;
        }
        // An online match's machine, on its way to the mode select.
        if let Some(n) = self.net.as_mut().filter(|n| n.session.is_none() && n.watch.is_none()) {
            let until = now() + BOOT_MS;
            while n.session.is_none() && now() < until {
                match n.boot.step(&mut self.machine, n.side) {
                    Ok(Some(mut s)) => {
                        s.dcs = n.dcs.take();
                        if let Some(d) = s.dcs.as_mut() {
                            hush(d);
                        }
                        if n.watching {
                            let mut w = net::Watch::new(s);
                            n.tape.drain(..).for_each(|p| w.receive(&p));
                            n.watch = Some(w);
                            break;
                        }
                        n.session = Some(s);
                    }
                    Ok(None) => {}
                    Err(e) => {
                        js_net_ended(&e);
                        self.net_stop();
                        break;
                    }
                }
            }
            steps = 0;
        }
        let mut ran = false;
        for i in 0..steps {
            if self.stopped {
                break;
            }
            let online = self.net.is_some();
            if !online {
                let [a, b, c] = self.ports.borrow_mut().take();
                let board = &mut self.machine.board;
                (board.ports[0], board.ports[1], board.ports[3]) = (a, b, c);
            }
            let board = &mut self.machine.board;
            // With the display list the picture is drawn only when
            // a screen needs it (scanout draws what waits).
            board.set_lazy(self.use_list);
            // The menu's options, and the keys that do the same.
            if let Some(v) = board.menu.want_filter.take() {
                FILTER.with(|f| f.set(v));
            }
            if let Some(v) = board.menu.want_vector.take() {
                self.vector = v;
            }
            if let Some(v) = board.menu.want_wide.take() {
                WIDE.with(|w| w.set(v));
                js_save_wide(v);
            }
            if let Some(v) = board.menu.want_difficulty.take() {
                DIFFICULTY.with(|d| d.set(Some(v)));
                js_save_difficulty(v as i32);
            }
            board.menu.difficulty = DIFFICULTY.with(|d| match d.get() {
                Some(v) => v,
                None => {
                    let v = js_load_difficulty().clamp(-1, 1) as i8;
                    d.set(Some(v));
                    v
                }
            });
            board.menu.filter = FILTER.with(|f| f.get());
            board.menu.wide = Some(WIDE.with(|w| w.get()));
            board.menu.vector = self.vector;
            if !online {
                if std::mem::take(&mut board.menu.want_defaults) {
                    self.controls = Default::default();
                    js_save_controls(&self.controls.text());
                    board.menu.binds.clear();
                }
                if board.menu.binds.is_empty() {
                    board.menu.set_binds(self.controls.names());
                }
            }
            self.inner.set(0);
            let t0 = now();
            let r = if online {
                match self.net_step() {
                    Ok(r) => ran |= r,
                    Err(why) => {
                        js_net_ended(&why);
                        self.net_stop();
                        break;
                    }
                }
                Ok(())
            } else {
                ran = true;
                self.machine.run_frame()
            };
            perf_add(0, now() - t0);
            perf_add(5, 1.0);
            if let Err(s) = r {
                self.stopped = true;
                let why = match &s {
                    Stop::Panic { msg, .. } if msg == "stopped" => format!("the game waited for a key inside one frame ({MAX_INNER} frames)"),
                    s => format!("{s:?}"),
                };
                web_sys::console::error_1(&format!("stopped at frame {}: {why}", self.machine.board.frames).into());
                js_stopped(&why);
            }
            let b = &mut self.machine.board;
            if std::mem::take(&mut b.menu.want_online) {
                b.menu.captured();
                js_net_open();
            }
            let samples = std::mem::take(&mut b.sound.samples);
            if !samples.is_empty() {
                self.pcm.clear();
                self.pcm.extend(samples.iter().map(|&v| v as f32 / 32768.0 * GAIN));
                js_sound(&self.pcm);
            }
            self.count += 1;
            if online {
                // (That CMOS is the match's.)
            } else if self.count == CREDITS_AT {
                umk3::credits_top_up(&mut b.cmos, START_CREDITS);
            }
            FRAMES.with(|f| f.set(b.frames as f64));
            if self.count % 274 == 0 && !online {
                if b.cmos != self.saved {
                    self.saved.clone_from(&b.cmos);
                    let d: Vec<u8> = b.cmos.iter().flat_map(|w| w.to_le_bytes()).collect();
                    js_save_cmos(&d);
                }
            }
            if i + 1 == steps && ran && !self.lobby.open {
                let t1 = now();
                let mut listed = false;
                if self.use_list {
                    let mut ups = Vec::new();
                    self.prep.set_vector(self.vector, &mut ups);
                    let f = self.prep.prepare(b, &mut ups);
                    listed = f.is_some();
                    let Some((g, _)) = self.gpu.as_mut() else { return };
                    g.list.upload(&g.queue, ups);
                    g.list.frame(f);
                    self.list_at = t;
                }
                let t2 = now();
                perf_add(1, t2 - t1);
                // Without a list (a page the CPU drew into, not from blits
                // alone, or the list off) the picture is shown from this.
                if !listed {
                    b.scanout(&mut self.rgba);
                    let Some((g, _)) = self.gpu.as_mut() else { return };
                    g.upload(&self.rgba);
                }
                perf_add(2, now() - t2);
            }
        }
        // What is new, at the menu or in the lobby over it.
        let b = &self.machine.board;
        if self.net.is_none() && !self.paused && b.game_state() == 0x14 && b.menu.capture.is_none() && self.lobby.has_news() {
            if self.lobby.bare() {
                self.lobby.dress(&b.rom, &b.gfx);
            }
            self.lobby.now = t;
            self.lobby.show_news();
            self.lobby_up = true;
            self.keys.clear();
            self.nav = (!0, 0.0);
            self.keys_changed();
            self.lobby_done();
        }
        if self.lobby.open {
            self.lobby_frame(t);
        }
        let lobby = self.lobby.open;
        let lt = (((t - self.list_at) / 1000.0) / FRAME_SECONDS).clamp(0.0, 1.0) as f32;
        let t3 = now();
        let Some((g, _)) = self.gpu.as_mut() else { return };
        g.filter = umk3::gpu::Filter::from_index(FILTER.with(|i| i.get()));
        // (The lobby is drawn as wide as the picture.)
        g.crop = if lobby || WIDE.with(|w| w.get()) { 0 } else { u32::MAX };
        let b = &self.machine.board;
        if let Some(strip) = self.hud.update(&b.menu, None, &b.rom, &b.gfx, self.pw) {
            g.overlay(strip);
        }
        g.draw(self.use_list && !lobby, lt);
        perf_add(3, now() - t3);
        perf_add(4, 1.0);
    }
}

// ---- the level viewer (web/page/levels.html): the stages' backgrounds
// from the ROM set, no game running.

thread_local! {
    static LEVEL_ROMS: RefCell<Option<umk3::roms::Roms>> = const { RefCell::new(None) };
    /// The program ROM as read (patches are what differs from it), and
    /// the edits' undo steps (a byte offset and the bytes there before).
    static LEVEL_ORIG: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static LEVEL_UNDO: RefCell<Vec<Vec<(usize, Vec<u8>)>>> = const { RefCell::new(Vec::new()) };
}

fn level_prog<R>(f: impl FnOnce(&mut Vec<u8>) -> R) -> Option<R> {
    LEVEL_ROMS.with(|r| r.borrow_mut().as_mut().map(|r| f(&mut r.prog)))
}

/// Reads the ROM set for the level viewer; the stages and their layers as
/// JSON: `[{id, name, layers: [{slot, module, x, y}]}]` (module as hex).
#[wasm_bindgen]
pub fn level_open(zip: Vec<u8>, zip2: Option<Vec<u8>>) -> Result<String, String> {
    use std::fmt::Write;
    use umk3_port::native::level;
    let mut zips: Vec<&[u8]> = vec![&zip];
    if let Some(z) = &zip2 {
        zips.push(z);
    }
    let mut roms = umk3::roms::from_zips(&zips)?;
    roms.snd = None;
    let mut j = String::from("[");
    for (i, st) in level::stages(&roms.prog).iter().enumerate() {
        if i > 0 {
            j.push(',');
        }
        stage_json(&mut j, &roms.prog, st);
    }
    j.push(']');
    LEVEL_ORIG.with(|o| *o.borrow_mut() = roms.prog.clone());
    LEVEL_UNDO.with(|u| u.borrow_mut().clear());
    LEVEL_ROMS.with(|r| *r.borrow_mut() = Some(roms));
    Ok(j)
}

/// A stage as JSON: `{id, name, camera, wl, wr, wratio, layers: [{slot,
/// module, x, y, mw, mh, scroll, ratio}]}` (see `level::Stage`).
fn stage_json(j: &mut String, prog: &[u8], st: &umk3_port::native::level::Stage) {
    use std::fmt::Write;
    use umk3_port::native::level;
    let name = level::stage_name(st.id).replace('"', "'");
    let _ = write!(
        j,
        "{{\"id\":{},\"name\":\"{}\",\"camera\":{},\"cy\":{},\"wl\":{},\"wr\":{},\"wratio\":{},\"layers\":[",
        st.id, name, st.camera, st.camera_y, st.world.0, st.world.1, st.world_ratio
    );
    for (k, l) in st.layers.iter().enumerate() {
        let (mw, mh) = level::module_records(prog, l.module).map_or((0, 0), |r| r.0);
        let _ = write!(
            j,
            "{}{{\"slot\":{},\"module\":\"{:08X}\",\"x\":{},\"y\":{},\"mw\":{},\"mh\":{},\"scroll\":{},\"ratio\":{}}}",
            if k > 0 { "," } else { "" },
            l.slot,
            l.module,
            l.x,
            l.y,
            mw,
            mh,
            l.scroll,
            l.ratio
        );
    }
    j.push_str("]}");
}

/// Stage `id` as the custom level open has it (JSON as [`level_open`]'s
/// entries); empty if there is no such stage.
#[wasm_bindgen]
pub fn level_stage(id: u32) -> String {
    level_prog(|p| {
        let mut j = String::new();
        if let Some(st) = umk3_port::native::level::stages(p).iter().find(|s| s.id == id) {
            stage_json(&mut j, p, st);
        }
        j
    })
    .unwrap_or_default()
}

/// A new custom level from stage `id`: the edits open so far dropped, the
/// stage's modules copied (see `level::make_custom`). Then
/// [`level_stage`], the edits, [`level_patch`].
#[wasm_bindgen]
pub fn level_custom_new(id: u32) -> Result<(), String> {
    LEVEL_UNDO.with(|u| u.borrow_mut().clear());
    LEVEL_ORIG.with(|o| {
        level_prog(|p| {
            p.copy_from_slice(&o.borrow());
            umk3_port::native::level::make_custom(p, id)
        })
    })
    .unwrap_or(Err("no ROM set open".into()))
}

/// (A real stage's modules are the same in the working copy: a custom
/// level only adds copies.)
/// Module `module` (hex) drawn whole: 20 bytes of i32 (width, height, its
/// first column and row in the module, little-endian, the block count),
/// then RGBA, then for each pixel the block that drew it (u16: its index
/// in the module + 1, 0 none). Empty if nothing draws.
#[wasm_bindgen]
pub fn level_picture(module: &str) -> Vec<u8> {
    let Ok(m) = u32::from_str_radix(module, 16) else { return vec![] };
    LEVEL_ROMS.with(|r| {
        let r = r.borrow();
        let Some(roms) = r.as_ref() else { return vec![] };
        let Some(p) = umk3_port::native::level::draw_module(&roms.prog, &roms.gfx, m) else { return vec![] };
        let mut v = Vec::with_capacity(20 + p.rgba.len());
        for n in [p.w as i32, p.h as i32, p.x0, p.y0, p.blocks as i32] {
            v.extend_from_slice(&n.to_le_bytes());
        }
        v.extend_from_slice(&p.rgba);
        for o in &p.owner {
            v.extend_from_slice(&o.to_le_bytes());
        }
        v
    })
}

/// Module `module`'s (hex) blocks as JSON, in its own order: `[{x, y, w,
/// h, z, fx, fy, image, palette, address, gfx, colours, drawn: [x, y, w,
/// h] or null}]` (addresses as hex).
#[wasm_bindgen]
pub fn level_blocks(module: &str) -> String {
    use std::fmt::Write;
    let Ok(m) = u32::from_str_radix(module, 16) else { return "[]".into() };
    LEVEL_ROMS.with(|r| {
        let r = r.borrow();
        let Some(roms) = r.as_ref() else { return "[]".into() };
        let Some(p) = umk3_port::native::level::draw_module(&roms.prog, &roms.gfx, m) else { return "[]".into() };
        let mut j = String::from("[");
        for (i, b) in p.list.iter().enumerate() {
            let drawn = b.drawn.map_or("null".into(), |(x, y, w, h)| format!("[{x},{y},{w},{h}]"));
            let _ = write!(
                j,
                "{}{{\"x\":{},\"y\":{},\"w\":{},\"h\":{},\"z\":{},\"fx\":{},\"fy\":{},\"image\":{},\"palette\":{},\"address\":\"{:08X}\",\"gfx\":\"{:08X}\",\"colours\":\"{:08X}\",\"drawn\":{}}}",
                if i > 0 { "," } else { "" },
                b.x, b.y, b.w, b.h, b.z, b.flip_x, b.flip_y, b.image, b.palette, b.address, b.gfx, b.colours, drawn
            );
        }
        j.push(']');
        j
    })
}

/// Starts an edit of module `module` (hex): its blocks as they are now
/// kept for [`level_undo`]. Then any number of [`level_set_block`].
#[wasm_bindgen]
pub fn level_edit_begin(module: &str) {
    let Ok(m) = u32::from_str_radix(module, 16) else { return };
    level_prog(|p| keep_for_undo(p, m));
}

/// Keeps what an edit of module `m` may change, for [`level_undo`].
fn keep_for_undo(p: &[u8], m: u32) {
    keep_ranges(p, umk3_port::native::level::edit_ranges(p, m));
}

/// A copy of block `index` of module `module` (hex), 8 columns along:
/// its index, or an error.
#[wasm_bindgen]
pub fn level_copy_block(module: &str, index: usize) -> Result<usize, String> {
    let m = u32::from_str_radix(module, 16).map_err(|_| "not a module")?;
    level_prog(|p| {
        keep_for_undo(p, m);
        let r = umk3_port::native::level::copy_block(p, m, index, 8);
        if r.is_err() {
            undo_drop();
        }
        r
    })
    .unwrap_or(Err("no ROM set open".into()))
}

/// Removes block `index` of module `module` (hex).
#[wasm_bindgen]
pub fn level_remove_block(module: &str, index: usize) -> Result<(), String> {
    let m = u32::from_str_radix(module, 16).map_err(|_| "not a module")?;
    level_prog(|p| {
        keep_for_undo(p, m);
        let r = umk3_port::native::level::remove_block(p, m, index);
        if r.is_err() {
            undo_drop();
        }
        r
    })
    .unwrap_or(Err("no ROM set open".into()))
}

/// Sets block `index`'s image and palette (entries in its module's tables).
#[wasm_bindgen]
pub fn level_set_image(module: &str, index: usize, image: u32, palette: u32) -> Result<(), String> {
    let m = u32::from_str_radix(module, 16).map_err(|_| "not a module")?;
    level_prog(|p| {
        keep_for_undo(p, m);
        let r = umk3_port::native::level::set_image(p, m, index, image, palette);
        if r.is_err() {
            undo_drop();
        }
        r
    })
    .unwrap_or(Err("no ROM set open".into()))
}

/// Block `index` of module `module` (hex; any stage's) for the
/// clipboard: hex (see `level::Clip`), empty if there is none.
#[wasm_bindgen]
pub fn level_clip_block(module: &str, index: usize) -> String {
    let Ok(m) = u32::from_str_radix(module, 16) else { return String::new() };
    level_prog(|p| umk3_port::native::level::clip_block(p, m, index).map(|c| c.to_hex())).flatten().unwrap_or_default()
}

/// Adds the clipboard's block (`level_clip_block`'s hex) to module
/// `module` (hex) at column `x`, row `y`: its index, or an error.
#[wasm_bindgen]
pub fn level_paste_block(module: &str, clip: &str, x: i32, y: i32) -> Result<usize, String> {
    use umk3_port::native::level;
    let m = u32::from_str_radix(module, 16).map_err(|_| "not a module")?;
    let clip = level::Clip::from_hex(clip).ok_or("the clipboard holds no block")?;
    level_prog(|p| {
        keep_ranges(p, level::import_ranges(p));
        let r = level::paste_block(p, m, &clip, x, y);
        if r.is_err() {
            undo_drop();
        }
        r
    })
    .unwrap_or(Err("no ROM set open".into()))
}

/// Makes module `module`'s layer (hex) show a copy of module `source`
/// (hex; any stage's): the copy's address (hex), or an error.
#[wasm_bindgen]
pub fn level_replace_layer(module: &str, source: &str) -> Result<String, String> {
    use umk3_port::native::level;
    let m = u32::from_str_radix(module, 16).map_err(|_| "not a module")?;
    let s = u32::from_str_radix(source, 16).map_err(|_| "not a module")?;
    level_prog(|p| {
        keep_ranges(p, level::import_ranges(p));
        let r = level::replace_layer(p, m, s);
        if r.is_err() {
            undo_drop();
        }
        r.map(|c| format!("{c:08X}"))
    })
    .unwrap_or(Err("no ROM set open".into()))
}

fn keep_ranges(p: &[u8], ranges: Vec<(usize, usize)>) {
    let step: Vec<(usize, Vec<u8>)> = ranges.into_iter().map(|(a, n)| (a, p[a..a + n].to_vec())).collect();
    LEVEL_UNDO.with(|u| u.borrow_mut().push(step));
}

/// (An edit that did not happen: its undo step dropped.)
fn undo_drop() {
    LEVEL_UNDO.with(|u| u.borrow_mut().pop());
}

/// Sets block `index` of module `module` (hex): place, depth, flips. Its
/// index after (the blocks are kept in x order), -1 if it is not one.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn level_set_block(module: &str, index: usize, x: i32, y: i32, z: u32, fx: bool, fy: bool) -> i32 {
    let Ok(m) = u32::from_str_radix(module, 16) else { return -1 };
    level_prog(|p| umk3_port::native::level::set_block(p, m, index, x, y, z, fx, fy)).flatten().map_or(-1, |i| i as i32)
}

/// Undoes the last edit: "undone", or empty if there is none.
#[wasm_bindgen]
pub fn level_undo() -> String {
    let Some(step) = LEVEL_UNDO.with(|u| u.borrow_mut().pop()) else { return String::new() };
    // (In reverse: a range kept twice gets its first copy.)
    level_prog(|p| {
        for (at, old) in step.iter().rev() {
            p[*at..*at + old.len()].copy_from_slice(old);
        }
    });
    umk3_port::native::level::forget();
    "undone".into()
}

/// The edits as patch text (the words that differ from the ROM as read).
#[wasm_bindgen]
pub fn level_patch() -> String {
    LEVEL_ORIG.with(|o| level_prog(|p| umk3_port::native::level::patch_text(&o.borrow(), p))).unwrap_or_default()
}

/// Drops every edit and applies patch `text` (empty: none) to the ROM as
/// read: the number of words it writes.
#[wasm_bindgen]
pub fn level_load_patch(text: &str) -> Result<usize, String> {
    LEVEL_UNDO.with(|u| u.borrow_mut().clear());
    LEVEL_ORIG.with(|o| level_prog(|p| {
        p.copy_from_slice(&o.borrow());
        umk3_port::native::level::apply_patch(p, text)
    }))
    .unwrap_or(Err("no ROM set open".into()))
}
