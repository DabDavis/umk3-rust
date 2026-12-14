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
use std::collections::VecDeque;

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
/// The pages' first row, and the rows' distance.
const ROWS_Y: u32 = 160;
const ROW: u32 = 15;
/// Frames the F3 reminder is shown, then not.
const BLINK: u32 = 40;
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
    /// Whose controls, keys or pad.
    Controls,
    /// One player's keys or pad, an action a row.
    Bind,
}

#[derive(Clone)]
struct Line {
    text: String,
    x: u32,
    y: u32,
    big: bool,
    lit: bool,
}

/// Controls pressed at once.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressed {
    pub bits: u16,
    /// With something pressed before still held.
    pub with: bool,
    /// A while after the one before.
    pub later: bool,
}

/// The presses kept.
const KEPT: usize = 32;
/// Frames after which a press is a thing of its own, and up to which two
/// buttons count as pressed at once.
const LATER: u32 = 40;
const AT_ONCE: u32 = 2;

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
    /// Practice: the fighters are on screen; what each side holds (bits as
    /// the app's input.rs has them: the stick, HP BL HK, LP LK RN), what
    /// it pressed lately, and whether the side not practising did at all.
    pub fighting: bool,
    pub pads: [u16; 2],
    pub history: [VecDeque<Pressed>; 2],
    pub other: bool,
    /// Counts the changes of those.
    pub pads_n: u32,
    /// The frames since each side last pressed something.
    since: [u32; 2],
    /// The picture filter and vector mode as they are (set by the host).
    pub filter: u8,
    pub vector: bool,
    /// What the options asked for since the host last looked.
    pub want_filter: Option<u8>,
    pub want_vector: Option<bool>,
    /// Wide screen shown (set by the host; None: the picture has no
    /// margins to show), and what the options asked for.
    pub wide: Option<bool>,
    pub want_wide: Option<bool>,
    /// The CPU's difficulty: -1 easy, 0 normal (the arcade's), 1 hard (set
    /// by the host, which keeps it; [`super::cpu::skill_ld`]), and what the
    /// options asked for.
    pub difficulty: i8,
    pub want_difficulty: Option<i8>,
    /// Online play: this machine goes from one two player match to the
    /// next, no credits taken, and never stops at the menu.
    pub versus: bool,
    /// The host has an online lobby; it was asked for.
    pub online_here: bool,
    pub want_online: bool,
    /// Online: the mode of the last match (0 one on one, 1 two on two),
    /// and the frames of this choice.
    pub mode: u32,
    /// The mode is the lobby's: nothing to choose.
    pub set: bool,
    /// The match is over: the side that won (-1: neither).
    pub over: Option<i32>,
    /// Sounds the host's own screens (the lobby) want played.
    pub beeps: Vec<u32>,
    clock: u32,
    /// Frames of the menu's process: the F3 reminder flashes by it.
    blink: u32,
    /// The controls' names, by slot (set by the host): for each player the
    /// keys of [`ACTIONS`], then the pad's buttons of [`PAD_ACTIONS`].
    pub binds: Vec<String>,
    /// The slot the next key or button pressed is for: the host sees to it
    /// and says [`Menu::captured`].
    pub capture: Option<usize>,
    /// The frames that may still take.
    patience: u32,
    /// All the controls as they were at first, please.
    pub want_defaults: bool,
    /// Bind's: 0 and 1 player 1's keys and pad, 2 and 3 player 2's.
    group: usize,
    /// Frames for which what is pressed is not for the menu.
    quiet: u32,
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

/// What a key can be for; a pad's buttons: all but the stick.
pub const ACTIONS: [&str; 12] = ["UP", "DOWN", "LEFT", "RIGHT", "HIGH PUNCH", "BLOCK", "HIGH KICK", "LOW PUNCH", "RUN", "LOW KICK", "START", "COIN"];
pub const PAD_ACTIONS: &[&str] = ACTIONS.split_at(4).1;
/// Slots a player has.
pub const SLOTS: usize = ACTIONS.len() + PAD_ACTIONS.len();

const GROUPS: [&str; 4] = ["PLAYER 1 KEYS", "PLAYER 1 PAD", "PLAYER 2 KEYS", "PLAYER 2 PAD"];
/// Frames a key or button is waited for (ten seconds).
const PATIENCE: u32 = 547;
/// Online: the frames there are to choose the mode in, and the first of
/// them, in which a button is still the last fight's.
const CHOOSE: u32 = 15 * 55;
const CHOOSE_FROM: u32 = 45;
/// The mode boxes' distance.
const BOX_STEP: u32 = 0x82;

/// A controls page's actions.
fn group_actions(group: usize) -> &'static [&'static str] {
    if group % 2 == 0 { &ACTIONS } else { PAD_ACTIONS }
}

/// The slot of a controls page's row.
fn slot_of(group: usize, row: usize) -> usize {
    group / 2 * SLOTS + if group % 2 == 0 { 0 } else { ACTIONS.len() } + row
}

const FILTERS: [&str; 3] = ["OFF", "SMOOTH", "ARCADE CRT"];
const DIFFICULTIES: [&str; 3] = ["EASY", "NORMAL", "HARD"];
const MAIN: [(&str, &str); 4] = [
    ("PRACTICE", "NO CLOCK, NO LOSING. START LEAVES."),
    ("ONLINE", "FIGHT SOMEONE FAR AWAY."),
    ("OPTIONS", "CONTROLS, PICTURE, DIFFICULTY."),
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

/// Each side's matches won.
const MATCHES: [u32; 2] = [0x0106_22F0, 0x0106_2300];

/// Online, after a match (the credits screen would come): the next one.
/// True when it went.
pub fn next_match(c: &mut Ctx) -> bool {
    if !c.mem.menu().is_some_and(|m| m.versus) {
        return false;
    }
    let won = MATCHES.map(|a| c.rf(a, 16) as u16 as i16 > 0);
    menu(c).over = Some(match won {
        [true, false] => 0,
        [false, true] => 1,
        _ => -1,
    });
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
        m.clock = 0;
        m.capture = None;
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
    m.blink = m.blink.wrapping_add(1);
    m.dirty |= m.blink % BLINK == 0 && matches!(m.page, Page::Top | Page::Main) && !m.versus;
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
    if m.versus && m.set {
        return Vec::new();
    }
    if m.versus {
        let small = |text: String, y: u32| Line { text, x: 200, y, big: false, lit: false };
        return vec![
            Line { text: "CHOOSE THE FIGHT".into(), x: 200, y: 164, big: true, lit: true },
            small("LEFT OR RIGHT, THEN START OR A BUTTON.".into(), 190),
            small("EITHER PLAYER MAY CHOOSE.".into(), 204),
            small(format!("STARTS BY ITSELF IN {}", CHOOSE.saturating_sub(m.clock) / 55), 218),
        ];
    }
    // (The options' seven rows closer together, to fit the box.)
    let step = if m.page == Page::Options { 11 } else { ROW };
    let row = |text: String, n: usize| Line { text, x: 200, y: ROWS_Y + n as u32 * step, big: false, lit: m.sel == n };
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
            // Where to tell of a bug or ask for something, flashing.
            if m.blink / BLINK % 2 == 0 {
                l.push(Line { text: "PRESS F3 TO REPORT A BUG OR REQUEST A FEATURE".into(), x: 200, y: 240, big: false, lit: false });
            }
            l
        }
        Page::Options => vec![
            row(format!("PICTURE: {}", FILTERS[m.filter as usize % 3]), 0),
            row(format!("VECTOR ART: {}", on_off(m.vector)), 1),
            row(format!("WIDE SCREEN: {}", m.wide.map_or("UNAVAILABLE", on_off)), 2),
            row(format!("DIFFICULTY: {}", DIFFICULTIES[(m.difficulty.clamp(-1, 1) + 1) as usize]), 3),
            row(format!("FREE PLAY: {}", on_off(free)), 4),
            row("CONTROLS".into(), 5),
            row("BACK".into(), 6),
        ],
        Page::Controls => {
            let mut l = Vec::new();
            for (n, name) in GROUPS.iter().chain(&["DEFAULTS", "BACK"]).enumerate() {
                l.push(Line { text: name.to_string(), x: [116, 284][n % 2], y: 166 + n as u32 / 2 * 22, big: false, lit: m.sel == n });
            }
            l
        }
        Page::Bind => {
            let acts = group_actions(m.group);
            let mut l = vec![Line { text: GROUPS[m.group].into(), x: 200, y: ROWS_Y, big: false, lit: false }];
            // (Four rows of them, the cursor's among them.)
            let first = m.sel.saturating_sub(2).min(acts.len() + 1 - 4);
            for n in first..first + 4 {
                let text = match acts.get(n) {
                    Some(_) if m.capture == Some(slot_of(m.group, n)) => format!("{}: PRESS A {}", acts[n], if m.group % 2 == 0 { "KEY" } else { "BUTTON" }),
                    Some(a) => format!("{a}: {}", m.binds.get(slot_of(m.group, n)).map_or("", |s| s.as_str())),
                    None => "BACK".into(),
                };
                l.push(Line { text, x: 200, y: ROWS_Y + (n - first + 1) as u32 * ROW, big: false, lit: m.sel == n });
            }
            l
        }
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
        return choose(c);
    }
    for n in std::mem::take(&mut menu(c).beeps) {
        beep(c, n);
    }
    if std::mem::take(&mut menu(c).redraw) {
        to_menu(c);
        return true;
    }
    let now = pads(c);
    let m = menu(c);
    if m.capture.is_some() {
        m.patience = m.patience.saturating_sub(1);
        if m.patience == 0 {
            m.captured();
        }
        sleep_top(c);
        return true;
    }
    let new = if m.quiet > 0 { 0 } else { now & !m.held };
    m.quiet = m.quiet.saturating_sub(1);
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
    let group = m.group;
    let rows = match page {
        Page::Online => 1,
        Page::Options => 7,
        Page::Controls => 6,
        Page::Bind => group_actions(group).len() + 1,
        _ => 4,
    };
    let (up_to, from) = match page {
        Page::Online => (Page::Main, 1),
        Page::Options => (Page::Main, 2),
        Page::Controls => (Page::Options, 5),
        Page::Bind => (Page::Controls, group),
        _ => (Page::Main, 3),
    };
    if new & BACK != 0 || go && sel == rows - 1 {
        turn_to(c, up_to, from);
    } else if page == Page::Controls && !go && new & (UP | DOWN | LEFT | RIGHT) != 0 {
        // (Two columns.)
        let m = menu(c);
        m.sel = match () {
            _ if new & UP != 0 => (sel + 4) % 6,
            _ if new & DOWN != 0 => (sel + 2) % 6,
            _ => sel ^ 1,
        };
        m.dirty = true;
        beep(c, 0x6E);
    } else if page == Page::Controls && go && sel < 4 {
        menu(c).group = sel;
        turn_to(c, Page::Bind, 0);
    } else if page == Page::Options && go && sel == 5 {
        turn_to(c, Page::Controls, 0);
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

/// Online: a frame of the choice of the next match, one on one or two on
/// two, by either player (both machines see both players' pads).
fn choose(c: &mut Ctx) -> bool {
    // (The hidden fighters too.)
    for flag in [0x0106_21E0, 0x0106_21F0, 0x0106_2200] {
        c.wf(flag, 16, 1);
    }
    let now = pads(c);
    let m = menu(c);
    let new = now & !m.held;
    m.held = now;
    // (As the last match was.)
    let first = m.clock == 0;
    m.clock += 1;
    m.dirty |= m.clock % 55 == 0;
    let (clock, was) = (m.clock, c.a[11]);
    let to = match () {
        _ if first || menu(c).set => menu(c).mode,
        _ if new & LEFT != 0 => 0,
        _ if new & RIGHT != 0 => 1,
        _ => was,
    };
    if to != was {
        mode_cursor(c, to);
        if !first {
            beep(c, 0x6E);
        }
    }
    let mode = c.a[11];
    menu(c).mode = mode;
    let (one, two) = (new & GO[0] != 0, new & GO[1] != 0);
    if menu(c).set && clock >= 4 {
        both_in(c, 0, mode);
    } else if clock >= CHOOSE || clock >= CHOOSE_FROM && (one || two) {
        both_in(c, (two && !one) as usize, mode);
    } else {
        sleep_top(c);
    }
    true
}

/// The mode select's highlight from the label A11 to label `to`.
fn mode_cursor(c: &mut Ctx, to: u32) {
    let by = to.wrapping_sub(c.a[11]).wrapping_mul(BOX_STEP);
    for (label, palette) in [(c.a[11], PALETTE_OFF), (to, PALETTE_LIT)] {
        let keep = c.a;
        c.a[11] = label;
        c.a[1] = c.movi(palette);
        c.call(super::menu::mode_set_palette, RET);
        c.a = keep;
    }
    c.a[11] = to;
    let mut o = c.a[8];
    while o != 0 {
        let x = c.rf(o + 0x90, 16);
        c.wf(o + 0x90, 16, x.wrapping_add(by) & 0xFFFF);
        o = c.rl(o + 0x20);
    }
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
            let m = menu(c);
            let Some(on) = m.wide else { return false };
            m.wide = Some(!on);
            m.want_wide = Some(!on);
        }
        (Page::Options, 3) => {
            let m = menu(c);
            let v = (m.difficulty.clamp(-1, 1) + if left { 3 } else { 2 }) % 3 - 1;
            m.difficulty = v;
            m.want_difficulty = Some(v);
        }
        (Page::Options, 4) => {
            let v = (adj(c, ADJ_FREE_PLAY) == 0) as u32;
            adj_set(c, ADJ_FREE_PLAY, v);
        }
        (Page::Controls, 4) if go => menu(c).want_defaults = true,
        (Page::Bind, n) if go => {
            let m = menu(c);
            m.capture = Some(slot_of(m.group, n));
            m.patience = PATIENCE;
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
    m.fighting = false;
    both_in(c, side, 0);
}

/// A two player game from the mode select, started by `side`, in `mode`
/// (the play mode).
fn both_in(c: &mut Ctx, side: usize, mode: u32) {
    c.wf(P_STATE[side ^ 1], 16, 3);
    c.a[11] = mode;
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
    /// The host has given the key or button asked for ([`Menu::capture`]), or
    /// will not. (Whatever is held now was pressed for that.)
    pub fn captured(&mut self) {
        self.capture = None;
        self.quiet = 6;
        self.dirty = true;
    }

    /// The controls' names.
    pub fn set_binds(&mut self, names: Vec<String>) {
        self.binds = names;
        self.dirty = true;
    }

    /// The side practising.
    pub fn side(&self) -> usize {
        self.side
    }

    /// Nothing has been pressed.
    fn forget(&mut self) {
        self.pads = [0; 2];
        self.history = Default::default();
        self.other = false;
        self.since = [LATER; 2];
        self.pads_n = self.pads_n.wrapping_add(1);
    }

    /// What the sides hold in this frame.
    fn watch(&mut self, pads: [u16; 2]) {
        for (n, held) in pads.into_iter().enumerate() {
            let was = std::mem::replace(&mut self.pads[n], held);
            self.since[n] = self.since[n].saturating_add(1);
            if held == was {
                continue;
            }
            self.pads_n = self.pads_n.wrapping_add(1);
            let new = held & !was;
            if new == 0 {
                continue;
            }
            self.other |= n != self.side;
            let since = std::mem::take(&mut self.since[n]);
            let h = &mut self.history[n];
            match h.back_mut() {
                // (Two buttons are seldom pressed in the very same frame.)
                Some(l) if since <= AT_ONCE && (new | l.bits) & 15 == 0 => l.bits |= new,
                last => {
                    let later = last.is_some() && since >= LATER;
                    h.push_back(Pressed { bits: new, with: held & was != 0, later });
                    if h.len() > KEPT {
                        h.pop_front();
                    }
                }
            }
        }
    }

    /// Practice's part of a frame, before the game's: `ram` reads and
    /// writes a word, `ports` are the inputs (the caller puts the real
    /// ones back after the frame).
    pub fn frame(&mut self, mut rd: impl FnMut(u32) -> u16, ports: &mut [u16; 4]) -> Vec<(u32, u16)> {
        let mut out = Vec::new();
        if !self.practice {
            return out;
        }
        let state = rd(GAME_STATE);
        self.fighting = matches!(state, 2 | 5 | 7);
        if state == 4 {
            self.forget();
        }
        match state {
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
        if self.fighting {
            self.watch([0, 1].map(|n| !ports[0] >> (8 * n) & 0x7F | (!ports[1] >> (4 * n) & 7) << 7));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presses() {
        let mut m = Menu::default();
        m.forget();
        // Down, then forward with down held, then both punches a frame apart.
        for (bits, frames) in [(2, 5), (2 | 8, 5), (8, 5), (0, 5), (0x10, 1), (0x90, 5), (0, 60), (1, 1)] {
            for _ in 0..frames {
                m.watch([bits, 0]);
            }
        }
        let p = |bits, with, later| Pressed { bits, with, later };
        assert_eq!(Vec::from(m.history[0].clone()), [p(2, false, false), p(8, true, false), p(0x90, false, false), p(1, false, true)]);
        assert!(!m.other);
        m.watch([1, 4]);
        assert!(m.other);
    }
}
