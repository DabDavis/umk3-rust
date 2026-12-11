//! The mode select as a main menu: its lower box, which held the prices
//! and credits, is a menu (practice, online, options, extra). Not in the
//! original: only on a machine that has a [`Menu`] ([`crate::Mem::menu`]),
//! so never when the rewrites are checked against the ROM.
//!
//! The menu's texts are drawn by a process of their own, with the game's
//! fonts, into obj_list0 (where the credits line was); the mode select's
//! loop ([`tick`]) has the controls.

use crate::ctx::Ctx;
use crate::Func;

/// Resume points: addresses no ROM code has (RET = the process-stack
/// call's own address + 70h).
const DRAW_AT: u32 = 0xE000_0000;
const DEMO_AT: u32 = 0xE000_0100;
const TITLE_AT: u32 = 0xE000_0200;
const SLEPT: u32 = 0xE000_0300;
const RET: u32 = 0xE000_0400;

pub static FUNCS: &[Func] = &[
    Func { addr: DRAW_AT + 0x70, name: "menu_line_drawn", run: line_drawn, cycles: 0 },
    Func { addr: DEMO_AT + 0x70, name: "menu_back", run: to_menu, cycles: 0 },
    Func { addr: TITLE_AT + 0x70, name: "menu_titled", run: titled, cycles: 0 },
    Func { addr: SLEPT, name: "menu_slept", run: slept, cycles: 0 },
];

const OBJ_LIST0: u32 = 0x0105_DC10;
const OBJ_LIST1: u32 = 0x0105_DC30;
const GAME_STATE: u32 = 0x0106_0960;
const P_STATE: [u32; 2] = [0x0106_09A0, 0x0106_1550];
const PALETTE_OFF: u32 = 0xFFDD_7450;
const PALETTE_LIT: u32 = 0xFFA6_53C0;
/// The cursor's boxes are put this far right while the menu has the stick.
const AWAY: u32 = 0x400;
const ADJ_FREE_PLAY: u32 = 0x12;
const UNLOCKED: u32 = 0xEDB0;
/// Locked by choice (the original has 0, which here is no choice made).
const LOCKED: u32 = 0xEDB1;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Page {
    /// The stick is in the mode boxes above.
    #[default]
    Top,
    Main,
    Options,
    Extra,
    Online,
}

#[derive(Clone)]
struct Line {
    text: String,
    x: u32,
    y: u32,
    big: bool,
    lit: bool,
}

/// The menu's state, and what the window and the page share with it.
#[derive(Default, Clone)]
pub struct Menu {
    /// Practice: both sides in, no clock, health comes back.
    pub practice: bool,
    /// The side practising (0 or 1): it picks both fighters.
    side: usize,
    /// Its pad moves the other side's picker once it has been let go.
    let_go: bool,
    /// Each side's health last frame, and the frames since it changed.
    health: [(u16, u32); 2],
    /// The picture filter and vector mode as they are (set by the host).
    pub filter: u8,
    pub vector: bool,
    /// What the options asked for since the host last looked.
    pub want_filter: Option<u8>,
    pub want_vector: Option<bool>,
    /// Online play: this machine goes from one two player match to the
    /// next, no credits taken, and never stops at the menu.
    pub versus: bool,
    /// The host has an online lobby; it was asked for.
    pub online_here: bool,
    pub want_online: bool,
    /// The mode select is to be drawn anew (something else was shown).
    pub redraw: bool,
    page: Page,
    sel: usize,
    held: u32,
    dirty: bool,
    lines: Vec<Line>,
    /// obj_list1's head while a line is drawn.
    list1: u32,
    /// As drawn: too few credits to start a game.
    short: bool,
}

const FILTERS: [&str; 3] = ["OFF", "SMOOTH", "ARCADE CRT"];
const MAIN: [(&str, &str); 4] = [
    ("PRACTICE", "NO CLOCK, NO LOSING. START LEAVES."),
    ("ONLINE", "FIGHT SOMEONE FAR AWAY."),
    ("OPTIONS", "PICTURE AND FREE PLAY."),
    ("EXTRA", "HIDDEN FIGHTERS, A GAME, A SHOW."),
];

fn menu<'a>(c: &'a mut Ctx) -> &'a mut Menu {
    c.mem.menu().expect("a machine with a menu")
}

/// Whether this machine has the main menu.
pub fn here(c: &mut Ctx) -> bool {
    c.mem.menu().is_some()
}

/// Credits are not taken (practice, online).
pub fn free(c: &mut Ctx) -> bool {
    c.mem.menu().is_some_and(|m| m.practice || m.versus)
}

/// Online, after a match (the credits screen would come): the next one.
/// True when it went.
pub fn next_match(c: &mut Ctx) -> bool {
    if !c.mem.menu().is_some_and(|m| m.versus) {
        return false;
    }
    to_menu(c);
    true
}

/// At boot, a hidden fighter's adjustment in A0, just compared with the
/// original's "unlocked": whether the fighter is locked. With a main menu
/// they are out unless its Extra page locked them.
pub fn locked(c: &mut Ctx) -> bool {
    if here(c) { c.a[0] == LOCKED } else { !c.z() }
}

pub fn practising(c: &mut Ctx) -> bool {
    c.mem.menu().is_some_and(|m| m.practice)
}

/// The mode select begins.
pub fn open(c: &mut Ctx) {
    if let Some(m) = c.mem.menu() {
        m.practice = false;
        m.page = Page::Top;
        m.sel = 0;
        // (Whatever is held now was pressed for something else.)
        m.held = !0;
    }
}

// ---------------------------------------------------------------- drawing

/// The menu's process: "SELECT MODE OF PLAY", then its lines.
pub fn process(c: &mut Ctx) {
    c.a[8] = c.movi(0xFFB9_38A0);
    c.a[9] = c.movi(0xD_00C8);
    super::pstk_call(c, TITLE_AT, 0xFFB6_2D70); // text_style_a
}

fn titled(c: &mut Ctx) {
    menu(c).dirty = true;
    slept(c);
}

fn sleep(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, SLEPT);
}

fn slept(c: &mut Ctx) {
    // A coin may have come in.
    let keep = c.a;
    c.call(super::hud::credits_short_start, RET);
    let short = c.c();
    c.a = keep;
    let m = menu(c);
    m.dirty |= short != m.short;
    if !std::mem::take(&mut m.dirty) {
        return sleep(c);
    }
    c.a[2] = c.movi(OBJ_LIST0);
    if c.call(super::objlist::obj_list_free, RET) {
        return;
    }
    let mut l = lines(c);
    l.reverse();
    menu(c).lines = l;
    draw_next(c);
}

/// Draws the last of the lines left: its objects go to an emptied
/// obj_list1, from where [`line_drawn`] takes them.
fn draw_next(c: &mut Ctx) {
    let Some((text, x, y, big)) = menu(c).lines.last().map(|l| (l.text.clone(), l.x, l.y, l.big)) else {
        return sleep(c);
    };
    let list1 = c.rl(OBJ_LIST1);
    menu(c).list1 = list1;
    c.wl(OBJ_LIST1, 0);
    // The string, in this process's own memory.
    let at = c.a[13] + 0x300;
    for (i, b) in text.bytes().take(60).chain([0]).enumerate() {
        c.wf(at + i as u32 * 8, 8, b as u32);
    }
    c.a[8] = at;
    c.a[9] = y << 16 | x;
    super::pstk_call(c, DRAW_AT, if big { 0xFFB6_2D70 } else { 0xFFB6_2FE0 });
}

fn line_drawn(c: &mut Ctx) {
    let m = menu(c);
    let lit = m.lines.pop().is_some_and(|l| l.lit);
    let list1 = m.list1;
    let first = c.rl(OBJ_LIST1);
    c.wl(OBJ_LIST1, list1);
    let mut o = first;
    while o != 0 {
        c.a[8] = o;
        c.a[0] = if lit { PALETTE_LIT } else { PALETTE_OFF };
        if c.call(super::objfx::obj_set_palette, RET) {
            return;
        }
        o = c.rl(o);
    }
    // The whole chain onto the end of obj_list0.
    let mut a = OBJ_LIST0;
    loop {
        let n = c.rl(a);
        if n == 0 {
            break;
        }
        a = n;
    }
    c.wl(a, first);
    draw_next(c);
}

fn lines(c: &mut Ctx) -> Vec<Line> {
    let unlocked = hidden_unlocked(c);
    let free = adj(c, ADJ_FREE_PLAY) != 0;
    let keep = c.a;
    c.call(super::hud::credits_short_start, RET);
    let short = c.c();
    c.a = keep;
    let m = menu(c);
    m.short = short;
    let row = |text: String, n: usize| Line { text, x: 200, y: 162 + n as u32 * 18, big: false, lit: m.sel == n };
    match m.page {
        Page::Top | Page::Main => {
            let mut l = Vec::new();
            for (n, (name, what)) in MAIN.iter().enumerate() {
                let lit = m.page == Page::Main && m.sel == n;
                l.push(Line { text: name.to_string(), x: [116, 284][n % 2], y: [164, 190][n / 2], big: true, lit });
                if lit {
                    l.push(Line { text: what.to_string(), x: 200, y: 219, big: false, lit: false });
                }
            }
            // (Nothing else here says why Start would do nothing.)
            if m.page == Page::Top && short {
                l.push(Line { text: "INSERT COIN".into(), x: 200, y: 219, big: false, lit: false });
            }
            l
        }
        Page::Options => vec![
            row(format!("PICTURE: {}", FILTERS[m.filter as usize % 3]), 0),
            row(format!("VECTOR ART: {}", on_off(m.vector)), 1),
            row(format!("FREE PLAY: {}", on_off(free)), 2),
            row("BACK".into(), 3),
        ],
        Page::Extra => vec![
            row(format!("HIDDEN FIGHTERS: {}", on_off(unlocked)), 0),
            row("THE HIDDEN GAME".into(), 1),
            row("FATALITY SHOW".into(), 2),
            row("BACK".into(), 3),
        ],
        Page::Online => vec![
            Line { text: "ONLINE PLAY IS IN THE BROWSER VERSION.".into(), x: 200, y: 176, big: false, lit: false },
            Line { text: "BACK".into(), x: 200, y: 214, big: false, lit: true },
        ],
    }
}

fn on_off(b: bool) -> &'static str {
    if b { "ON" } else { "OFF" }
}

// ------------------------------------------------------------- the controls

const UP: u32 = 1;
const DOWN: u32 = 2;
const LEFT: u32 = 4;
const RIGHT: u32 = 8;
const BACK: u32 = 0x10;
/// Start or an attack button of player 1, of player 2.
const GO: [u32; 2] = [0x20, 0x40];

fn pads(c: &mut Ctx) -> u32 {
    let in0 = !c.rf(0x0187_FF80, 16);
    let in1 = !c.rf(0x0187_FF90, 16);
    let in2 = !c.rf(0x0187_FFB0, 16);
    let mut b = (in0 | in0 >> 8) & 0xF;
    if (in0 | in0 >> 8) & 0x20 != 0 {
        b |= BACK;
    }
    if in0 & 0x50 != 0 || in1 & 3 != 0 || in2 & 4 != 0 {
        b |= GO[0];
    }
    if in0 & 0x5000 != 0 || in1 & 0x30 != 0 || in2 & 0x20 != 0 {
        b |= GO[1];
    }
    b
}

fn beep(c: &mut Ctx, n: u32) {
    let keep = c.a;
    c.a[0] = c.movi(n);
    c.call(super::sound::sound_call, RET);
    c.a = keep;
}

/// The mode select's highlight (label A11, boxes A8) off or back on.
fn top_shown(c: &mut Ctx, on: bool) {
    let keep = c.a;
    c.a[1] = c.movi(if on { PALETTE_LIT } else { PALETTE_OFF });
    c.call(super::menu::mode_set_palette, RET);
    c.a = keep;
    let mut o = c.a[8];
    while o != 0 {
        let x = c.rf(o + 0x90, 16);
        c.wf(o + 0x90, 16, if on { x.wrapping_sub(AWAY) } else { x.wrapping_add(AWAY) } & 0xFFFF);
        o = c.rl(o + 0x20);
    }
}

/// A frame of the mode select's loop; true when the menu has the
/// controls (the loop then only sleeps), or went somewhere (c.jump).
pub fn tick(c: &mut Ctx) -> bool {
    if menu(c).versus {
        // (The hidden fighters too.)
        for flag in [0x0106_21E0, 0x0106_21F0, 0x0106_2200] {
            c.wf(flag, 16, 1);
        }
        both_in(c, 0);
        return true;
    }
    if std::mem::take(&mut menu(c).redraw) {
        to_menu(c);
        return true;
    }
    let now = pads(c);
    let m = menu(c);
    let new = now & !m.held;
    m.held = now;
    let (page, sel) = (m.page, m.sel);
    if page == Page::Top {
        if new & DOWN == 0 {
            return false;
        }
        m.page = Page::Main;
        m.sel = 0;
        m.dirty = true;
        top_shown(c, false);
        beep(c, 0x6E);
        sleep_top(c);
        return true;
    }
    let go = new & (GO[0] | GO[1]) != 0;
    if page == Page::Main {
        let to = match () {
            _ if new & (UP | BACK) != 0 && (sel < 2 || new & BACK != 0) => {
                m.page = Page::Top;
                m.dirty = true;
                top_shown(c, true);
                // (Long enough to choose in again.)
                c.st_(c.a[13] + 0x1E0, 0, 0x3C0);
                beep(c, 0x6E);
                sleep_top(c);
                return true;
            }
            _ if new & UP != 0 => sel - 2,
            _ if new & DOWN != 0 && sel < 2 => sel + 2,
            _ if new & (LEFT | RIGHT) != 0 => sel ^ 1,
            _ => sel,
        };
        if to != sel {
            m.sel = to;
            m.dirty = true;
            beep(c, 0x6E);
        } else if go {
            if sel == 0 {
                practice(c, (new & GO[0] == 0) as usize);
                return true;
            }
            if sel == 1 && m.online_here {
                m.want_online = true;
                beep(c, 0x6E);
                sleep_top(c);
                return true;
            }
            turn_to(c, [Page::Main, Page::Online, Page::Options, Page::Extra][sel], 0);
        }
        sleep_top(c);
        return true;
    }
    // The other pages: rows, the last one back.
    let rows = if page == Page::Online { 1 } else { 4 };
    let from = match page {
        Page::Online => 1,
        Page::Options => 2,
        _ => 3,
    };
    if new & BACK != 0 || go && sel == rows - 1 {
        turn_to(c, Page::Main, from);
    } else if new & (UP | DOWN) != 0 && rows > 1 {
        m.sel = (sel + if new & UP != 0 { rows - 1 } else { 1 }) % rows;
        m.dirty = true;
        beep(c, 0x6E);
    } else if go || new & (LEFT | RIGHT) != 0 {
        if activate(c, page, sel, go, new & LEFT != 0) {
            return true;
        }
    }
    sleep_top(c);
    true
}

fn turn_to(c: &mut Ctx, page: Page, sel: usize) {
    let m = menu(c);
    (m.page, m.sel, m.dirty) = (page, sel, true);
    beep(c, 0x6E);
}

/// The mode select's loop sleeps a frame (FFA618D0).
fn sleep_top(c: &mut Ctx) {
    c.a[0] = c.movi(1);
    c.call(super::process::process_sleep, 0xFFA6_1920);
}

/// Options' and extra's rows; true when the screen is left.
fn activate(c: &mut Ctx, page: Page, sel: usize, go: bool, left: bool) -> bool {
    match (page, sel) {
        (Page::Options, 0) => {
            let m = menu(c);
            let v = (m.filter + if left { 2 } else { 1 }) % 3;
            m.filter = v;
            m.want_filter = Some(v);
        }
        (Page::Options, 1) => {
            let m = menu(c);
            m.vector = !m.vector;
            m.want_vector = Some(m.vector);
        }
        (Page::Options, 2) => {
            let v = (adj(c, ADJ_FREE_PLAY) == 0) as u32;
            adj_set(c, ADJ_FREE_PLAY, v);
        }
        (Page::Extra, 0) => {
            let v = if hidden_unlocked(c) { LOCKED } else { UNLOCKED };
            for (n, flag) in [(0x1F, 0x0106_21E0), (0x20, 0x0106_21F0), (0x21, 0x0106_2200)] {
                adj_set(c, n, v);
                c.wf(flag, 16, (v == UNLOCKED) as u32);
            }
        }
        (Page::Extra, 1 | 2) if go => {
            beep(c, 0x6F);
            for f in [0xFF9B_6460, 0xFF9B_2200] {
                // screen_reset_hud, proc_stack_reset
                if super::call_ptr(c, f, RET) {
                    return true;
                }
            }
            c.wf(c.a[13] + 0x20, 16, 5);
            super::pstk_call(c, DEMO_AT, if sel == 1 { 0xFFAC_CDA0 } else { 0xFF97_1CB0 });
            return true;
        }
        _ => return false,
    }
    menu(c).dirty = true;
    beep(c, 0x6E);
    false
}

fn adj(c: &mut Ctx, n: u32) -> u32 {
    let keep = c.a;
    c.a[0] = c.movi(n);
    c.call(super::cmos::adj_get, RET);
    let v = c.a[0];
    c.a = keep;
    v
}

fn adj_set(c: &mut Ctx, n: u32, v: u32) {
    let keep = c.a;
    // (Only onto sound adjustments: a fresh checksum would bless bad ones.)
    super::cmos::adj_checksum_ok(c);
    if c.z() {
        c.a[0] = n;
        c.a[1] = v;
        super::cmos::adj_set(c);
        super::cmos::adj_fix_checksum(c);
    }
    c.a = keep;
}

fn hidden_unlocked(c: &mut Ctx) -> bool {
    [0x0106_21E0, 0x0106_21F0, 0x0106_2200].into_iter().all(|a| c.rf(a, 16) != 0)
}

/// Any process: the screen cleared, the mode select again.
pub fn to_menu(c: &mut Ctx) {
    menu(c).practice = false;
    for f in [0xFF9B_6460, 0xFF9B_2200] {
        if super::call_ptr(c, f, RET) {
            return;
        }
    }
    super::jump_ptr(c, 0xFFB9_2B00); // coin_attract_start
}

// ---------------------------------------------------------------- practice

/// Practice chosen by `side`: as a one player game, but the other side in
/// too and no credits taken.
fn practice(c: &mut Ctx, side: usize) {
    let m = menu(c);
    m.practice = true;
    m.side = side;
    m.let_go = false;
    m.health = Default::default();
    both_in(c, side);
}

/// A two player game from the mode select, started by `side`.
fn both_in(c: &mut Ctx, side: usize) {
    c.wf(P_STATE[side ^ 1], 16, 3);
    c.a[11] = 0;
    c.a[9] = side as u32;
    super::game::mode_confirm_2on2_2af0(c);
}

/// Start in a practice fight: back to the menu.
pub fn start_leaves(c: &mut Ctx) -> bool {
    if !practising(c) || !matches!(c.rf(GAME_STATE, 16), 2 | 5 | 6 | 7) {
        return false;
    }
    to_menu(c);
    true
}

impl Menu {
    /// Practice's part of a frame, before the game's: `ram` reads and
    /// writes a word, `ports` are the inputs (the caller puts the real
    /// ones back after the frame).
    pub fn frame(&mut self, mut rd: impl FnMut(u32) -> u16, ports: &mut [u16; 4]) -> Vec<(u32, u16)> {
        let mut out = Vec::new();
        if !self.practice {
            return out;
        }
        match rd(GAME_STATE) {
            1 => self.practice = false,
            // The fighter select: once this side has picked, its stick and
            // buttons are the other side's.
            4 => {
                let st = |n: usize, rd: &mut dyn FnMut(u32) -> u16| rd(P_STATE[n]);
                if st(self.side, &mut rd) != 4 || st(self.side ^ 1, &mut rd) == 4 {
                    self.let_go = false;
                    return out;
                }
                let s0 = self.side as u32 * 8;
                let s1 = self.side as u32 * 4;
                let mine = (!ports[0] >> s0 & 0x7F, !ports[1] >> s1 & 7);
                self.let_go |= mine == (0, 0);
                let (o0, o1) = (8 - s0, 4 - s1);
                ports[0] |= 0x7F << s0;
                ports[1] |= 7 << s1;
                if self.let_go {
                    ports[0] &= !(mine.0 << o0);
                    ports[1] &= !(mine.1 << o1);
                }
            }
            // The fight: health comes back a second after the last hit.
            2 => {
                for (n, a) in [0x0106_0A60, 0x0106_1610].into_iter().enumerate() {
                    let h = rd(a);
                    let (was, n_still) = &mut self.health[n];
                    *n_still = if *was == h { *n_still + 1 } else { 0 };
                    *was = h;
                    if *n_still >= 55 && h < 0xA6 {
                        out.push((a, 0xA6));
                    }
                }
            }
            _ => {}
        }
        out
    }
}
