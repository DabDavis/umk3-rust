//! Online play in the window: the lobby over the menu, and the matches its
//! rooms come to. What web/page/net.js and web/src/lib.rs do in the
//! browser, here on the game's thread, with the lines of [`crate::line`].

use crate::line::{Event, Line};
use crate::lobby::json::{quote, Json};
use crate::lobby::{Lobby, Press};
use crate::{input, net};
use std::time::{Duration, Instant};
use umk3_port::native::dcs::Dcs;
use umk3_port::native::machine::Machine;

const SERVER: &str = "wss://texturepacks.art/umk3/ws";
const NEWS: &str = "https://texturepacks.art/umk3/news.json";
const RELEASES: &str = "https://github.com/DabDavis/umk3-rust/releases";
const PAGE: &str = "https://texturepacks.art/umk3/";
/// Without a word of the other player for so long, it is over.
const LOST: Duration = Duration::from_secs(12);
/// The last packets go on so long after the end, for the other side to get
/// there.
const LINGER: Duration = Duration::from_millis(1200);
/// What a frame gives to bringing a match's machine up, or catching up.
const SLICE: Duration = Duration::from_millis(12);
/// Escape again within this leaves a match.
const SURE: Duration = Duration::from_secs(3);

/// What the window hands over for it.
pub enum Input {
    /// A key pressed: its code and what it types, as the browser's.
    Key(String, String),
    /// The pointer at a place of the picture; pressed; its wheel.
    Point(f64, f64, bool, i32),
}

/// Whose the controls are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Whose {
    Game,
    /// The lobby's, or nobody's: not the game's.
    Lobby,
    /// A match's: one player's.
    Match,
    Watch,
}

/// How a frame went.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frame {
    /// There is no match: the game's own.
    None,
    /// A match's went by.
    Ran,
    /// None did.
    Waited,
}

struct Match {
    name: String,
    side: usize,
    /// The player on our side, in teams.
    mate: String,
    /// Teams, and no one on our side but us: both fighters are ours.
    solo: bool,
    watching: bool,
    boot: net::Boot,
    session: Option<net::Session>,
    watch: Option<net::Watch>,
    tape: Vec<Vec<u8>>,
    /// The player's own game.
    parked: Machine,
    dcs: Option<Box<Dcs>>,
    from: Instant,
    /// When each player was heard of last (None: no one at that place).
    heard: Vec<Option<Instant>>,
    /// The server says they left (the direct line may still hold).
    told: bool,
    over: Option<Instant>,
    /// The server says it is over: here too, by then.
    by: Option<Instant>,
    /// Escape was pressed.
    sure: Option<Instant>,
}

impl Match {
    /// Since the player least heard of was.
    fn quiet(&self) -> Duration {
        let of = self.heard.iter().enumerate().filter(|(i, _)| *i != self.side);
        of.filter_map(|(_, t)| t.map(|t| t.elapsed())).max().unwrap_or_default()
    }
}

pub struct Online {
    pub lobby: Lobby,
    line: Option<Line>,
    server: String,
    there: bool,
    /// The server is wanted, and tried again by then.
    wanted: bool,
    again: Option<Instant>,
    pinged: Instant,
    ms: i32,
    start: Instant,
    m: Option<Match>,
    pub(crate) id: String,
    /// The room on the way (`--join CODE`).
    pub join: String,
    up: bool,
    /// The pads as last seen, and when a direction held counts again.
    nav: (u32, Instant),
    #[cfg(not(target_os = "android"))]
    clipboard: Option<arboard::Clipboard>,
    /// The site's copy of what is new, from time to time.
    news: std::sync::mpsc::Receiver<String>,
    /// What a fight ended with, for the lobby to say.
    last: String,
}

impl Online {
    pub fn new(pw: usize, server: Option<String>) -> Online {
        let now = Instant::now();
        let mut lobby = Lobby::new(pw);
        // (Not to those who are new to the game.)
        match crate::config("news.txt").and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(t) => lobby.news_seen(t.trim().parse().unwrap_or(0)),
            None if crate::config("cmos.bin").is_some_and(|p| p.exists()) => lobby.news_seen(0),
            None => seen_news(Lobby::news_own()),
        }
        Online {
            lobby,
            news: watch_news(),
            line: None,
            server: server.unwrap_or_else(|| SERVER.into()),
            there: false,
            wanted: false,
            again: None,
            pinged: now,
            ms: -1,
            start: now,
            m: None,
            id: String::new(),
            join: String::new(),
            up: false,
            nav: (0, now),
            #[cfg(not(target_os = "android"))]
            clipboard: None,
            last: String::new(),
        }
    }

    fn now(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }

    pub fn whose(&self) -> Whose {
        match &self.m {
            _ if self.lobby.open => Whose::Lobby,
            Some(m) if m.watching => Whose::Watch,
            Some(_) => Whose::Match,
            None => Whose::Game,
        }
    }

    pub fn playing(&self) -> bool {
        self.m.is_some()
    }

    /// The lobby, from the menu or after a match.
    pub fn open(&mut self, g: &mut Machine) {
        let own = self.m.as_ref().map_or(&*g, |m| &m.parked);
        if self.id.is_empty() {
            self.id = net::id(&own.board.rom);
        }
        // (The graphics may be lent to a match.)
        if self.lobby.bare() {
            self.lobby.dress(&own.board.rom, &g.board.gfx);
        }
        let (name, face) = kept();
        self.lobby.now = self.now();
        let code = std::mem::take(&mut self.join);
        self.lobby.open(&name, face, &code);
        (self.up, self.nav.0) = (true, !0);
        self.wanted = true;
        if !self.there {
            self.connect();
        }
        self.done(g);
    }

    fn connect(&mut self) {
        self.again = None;
        if self.line.is_none() {
            match Line::new() {
                Ok(l) => self.line = Some(l),
                Err(e) => return self.lobby.say(&e, true),
            }
        }
        if let Some(l) = self.line.as_mut() {
            l.connect(&self.server);
        }
    }

    fn say(&self, m: String) {
        if let Some(l) = self.line.as_ref().filter(|_| self.there) {
            l.text(m);
        }
    }

    /// What the lobby wants, and the game's sounds for it.
    fn done(&mut self, g: &mut Machine) {
        for j in std::mem::take(&mut self.lobby.out) {
            let m = Json::parse(&j).unwrap_or(Json::Null);
            match m.str("do").as_str() {
                "hi" => self.say(format!("{{\"t\":\"hi\",\"v\":3,\"name\":{},\"face\":{},\"ver\":{}}}", quote(&m.str("name")), m.num("face"), quote(&self.id))),
                "name" => keep(&m.str("name"), m.num("face")),
                "update" => {
                    // (the program in place, else the page to download it)
                    if !crate::update::restart() {
                        crate::window::browse(RELEASES);
                    }
                }
                "seen" => seen_news(m.num("id")),
                "invite" => self.invite(&m.str("code")),
                "close" => {
                    (self.wanted, self.there, self.again) = (false, false, None);
                    self.lobby.connected(false);
                    if let Some(l) = self.line.as_mut() {
                        l.close();
                    }
                }
                _ => self.say(j),
            }
        }
        let beeps = std::mem::take(&mut self.lobby.beeps);
        if self.m.is_none() && g.board.game_state() == 0x14 {
            g.board.menu.beeps.extend(beeps);
        }
        if !self.lobby.open && std::mem::take(&mut self.up) && self.m.is_none() {
            // The game has the controls again; what is held was for the lobby.
            g.board.menu.captured();
        }
    }

    fn invite(&mut self, code: &str) {
        let link = format!("{PAGE}?join={code}");
        #[cfg(target_os = "android")]
        let ok = {
            crate::android::copy_text(&link);
            true
        };
        #[cfg(not(target_os = "android"))]
        let ok = {
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok();
            }
            self.clipboard.as_mut().is_some_and(|c| c.set_text(link).is_ok())
        };
        let text = if ok { "The link is copied: send it to someone.".to_string() } else { format!("Tell them the code: {code}") };
        self.lobby.say(&text, false);
    }

    /// What came, from the server and the other player, and the lobby's
    /// controls. Before every frame.
    pub fn before(&mut self, g: &mut Machine, inputs: Vec<Input>, pads: [(u16, u32); 2]) {
        if std::mem::take(&mut g.board.menu.want_online) {
            g.board.menu.captured();
            self.open(g);
        }
        self.lobby.now = self.now();
        while let Ok(t) = self.news.try_recv() {
            self.lobby.news_live(&t, true);
        }
        // (At the menu, or in the lobby over it.)
        if self.m.is_none() && g.board.game_state() == 0x14 && g.board.menu.capture.is_none() && self.lobby.has_news() {
            if self.lobby.bare() {
                self.lobby.dress(&g.board.rom, &g.board.gfx);
            }
            self.lobby.show_news();
            (self.up, self.nav.0) = (true, !0);
            self.done(g);
        }
        while let Some(e) = self.line.as_mut().and_then(|l| l.event()) {
            self.event(g, e);
        }
        let now = Instant::now();
        if self.wanted && !self.there && self.lobby.open && self.again.is_some_and(|t| now >= t) {
            self.connect();
        }
        if self.there && now - self.pinged > Duration::from_secs(4) {
            self.pinged = now;
            let at = self.now();
            self.say(format!("{{\"t\":\"ping\",\"at\":{at:.1},\"ms\":{}}}", self.ms));
        }
        for i in inputs {
            match i {
                Input::Key(code, key) if self.lobby.open => drop(self.lobby.key(&code, &key)),
                Input::Point(x, y, pressed, wheel) if self.lobby.open => self.lobby.point(x, y, pressed, wheel),
                Input::Key(code, _) if code == "Escape" => self.leave(g),
                _ => {}
            }
            self.done(g);
        }
        if self.lobby.open {
            self.pads(pads);
            self.done(g);
        }
        self.look(g);
    }

    /// Either pad, in the lobby.
    fn pads(&mut self, pads: [(u16, u32); 2]) {
        let now = Instant::now();
        let dirs = (pads[0].0 | pads[1].0) as u32 & 15;
        let b = pads[0].1 | pads[1].1;
        // (A, B, X, Y, Select, Start.)
        let buttons = [(0, Press::Go), (9, Press::Go), (1, Press::Back), (2, Press::Chat), (3, Press::Players), (8, Press::Players)];
        let held = dirs | (b & 0xffff) << 4;
        let mut new = held & !self.nav.0;
        if new & 15 != 0 {
            self.nav.1 = now + Duration::from_millis(400);
        } else if dirs != 0 && now > self.nav.1 {
            new |= dirs;
            self.nav.1 = now + Duration::from_millis(100);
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
    }

    fn event(&mut self, g: &mut Machine, e: Event) {
        match e {
            Event::Open => {
                self.there = true;
                self.lobby.connected(true);
                self.done(g);
            }
            Event::Closed => {
                self.there = false;
                self.lobby.connected(false);
                // (A match that goes straight to the other player goes on.)
                let direct = self.line.as_ref().is_some_and(|l| l.is_direct());
                if self.m.as_ref().is_some_and(|m| m.over.is_none()) && !direct {
                    self.end(g, "The connection was lost.");
                }
                self.lobby.say("The online server cannot be reached.", true);
                self.again = Some(Instant::now() + Duration::from_secs(3));
            }
            Event::Packet(p) => {
                let now = self.now();
                let Some(m) = self.m.as_mut() else { return };
                let who = if m.watching { 0 } else { p.get(1).map_or(0, |w| *w as usize) };
                if let Some(Some(h)) = m.heard.get_mut(who) {
                    *h = Instant::now();
                }
                if let Some(w) = m.watch.as_mut() {
                    w.receive(&p);
                } else if m.watching {
                    m.tape.push(p);
                } else if let Some(s) = m.session.as_mut() {
                    s.receive(&p, now);
                }
            }
            Event::Cut => {
                if let Some(m) = self.m.as_ref().filter(|m| m.over.is_none() && (m.told || !self.there)) {
                    let why = format!("{} left.", m.name);
                    self.end(g, &why);
                }
            }
            Event::Text(t) => {
                let Some(m) = Json::parse(&t) else { return };
                match m.str("t").as_str() {
                    "start" => self.begin(g, m.str("name"), m.num("side").clamp(0, 3) as usize, false, &m),
                    "watch" => {
                        let names: Vec<String> = m.list("names").iter().map(|n| match n {
                            Json::Str(s) => s.clone(),
                            _ => String::new(),
                        }).collect();
                        self.begin(g, names.join(" vs "), 0, true, &m);
                    }
                    "sig" => {
                        if let (Some(l), Ok(v)) = (self.line.as_ref(), serde_json::from_str::<serde_json::Value>(&t)) {
                            let other = self.m.as_ref().map_or(0, |m| m.side ^ 1);
                            l.signal(v["from"].as_u64().map_or(other, |f| f as usize), v["d"].clone());
                        }
                    }
                    "pong" => {
                        let at = serde_json::from_str::<serde_json::Value>(&t).ok().and_then(|v| v["at"].as_f64());
                        self.ms = at.map_or(-1, |at| (self.now() - at).round() as i32);
                    }
                    "gone" => {
                        let direct = self.line.as_ref().is_some_and(|l| l.is_direct());
                        if let Some(x) = self.m.as_mut().filter(|x| x.over.is_none()) {
                            if direct {
                                x.told = true;
                            } else {
                                self.end(g, &m.str("why"));
                            }
                        }
                    }
                    "over" => {
                        let why = m.str("why");
                        let Some(x) = self.m.as_mut().filter(|x| x.over.is_none()) else { return };
                        if !why.is_empty() {
                            return self.end(g, &why);
                        }
                        if let Some(w) = x.watch.as_mut() {
                            w.finish();
                        }
                        x.by = Some(Instant::now() + Duration::from_secs(if x.watching { 10 } else { 4 }));
                    }
                    _ => {
                        self.lobby.message(&t);
                        self.done(g);
                    }
                }
            }
        }
    }

    // ------------------------------------------------------- a match

    fn begin(&mut self, g: &mut Machine, name: String, side: usize, watching: bool, j: &Json) {
        self.drop(g);
        self.lobby.open = false;
        let mut parked = g.board.lend();
        let dcs = g.board.sound.dcs.take();
        let mut boot = net::Boot::new(&mut parked, j.num("seed") as u32, j.num("mode") as u32);
        std::mem::swap(&mut parked, g);
        let now = Instant::now();
        let n = if j.num("n") == 4 { 4 } else { 2 };
        // (In teams, a place may be empty: its mate plays both fighters.)
        let listed = j.list("here");
        let here: Vec<bool> = (0..n).map(|i| !matches!(listed.get(i), Some(Json::Bool(false)))).collect();
        boot.seats(&here);
        let heard = here.iter().map(|&h| h.then_some(now)).collect();
        self.m = Some(Match { name, side, mate: j.str("mate"), solo: n == 4 && !here[side ^ 2], watching, boot, session: None, watch: None, tape: vec![], parked, dcs, from: now, heard, told: false, over: None, by: None, sure: None });
        if let Some(l) = self.line.as_mut().filter(|_| !watching) {
            l.direct(side, (0..n).filter(|&i| i != side && here[i]).collect());
        }
    }

    /// The match is done with, here: the player's own game again.
    fn drop(&mut self, g: &mut Machine) {
        let Some(m) = self.m.take() else { return };
        if let Some(l) = self.line.as_mut() {
            l.hang();
        }
        let ended = std::mem::replace(g, m.parked);
        let b = &mut g.board;
        b.take_back(ended.board);
        b.sound.dcs = m.session.and_then(|s| s.dcs).or(m.watch.and_then(|mut w| w.dcs().take())).or(m.dcs);
        if let Some(d) = b.sound.dcs.as_mut() {
            hush(d);
        }
        b.menu.redraw = true;
    }

    /// It ended without a winner (`why`: said in the lobby).
    fn end(&mut self, g: &mut Machine, why: &str) {
        let Some(m) = &self.m else { return };
        if m.watching {
            self.say("{\"t\":\"watch\",\"on\":false}".into());
        } else if m.over.is_none() {
            self.say("{\"t\":\"result\",\"w\":-1}".into());
        }
        self.drop(g);
        self.open(g);
        if !why.is_empty() {
            eprintln!("online: {why}");
            self.lobby.say(why, true);
        }
    }

    /// Escape in a match.
    fn leave(&mut self, g: &mut Machine) {
        let Some(m) = self.m.as_mut().filter(|m| m.over.is_none()) else { return };
        if m.watching {
            return self.end(g, "");
        }
        if !m.sure.is_some_and(|t| t.elapsed() < SURE) {
            m.sure = Some(Instant::now());
            return;
        }
        self.say("{\"t\":\"leave\"}".into());
        self.drop(g);
        self.open(g);
    }

    pub fn picture(&mut self) -> &[u8] {
        let now = self.now();
        self.lobby.picture(now)
    }

    /// Whether the match is to go on.
    fn look(&mut self, g: &mut Machine) {
        let Some(m) = &self.m else { return };
        let now = Instant::now();
        if let Some(at) = m.over {
            if now - at > LINGER {
                self.drop(g);
            }
            return;
        }
        if m.by.is_some_and(|t| now > t) {
            return self.end(g, "");
        }
        let quiet = m.quiet();
        if !m.watching && (quiet > LOST || m.told && quiet > Duration::from_secs(2)) {
            let why = if m.told { format!("{} left.", m.name) } else { format!("Lost touch with {}.", m.name) };
            self.end(g, &why);
        }
    }

    /// A frame of the match, if there is one: `ports` reads the inputs.
    pub fn frame(&mut self, g: &mut Machine, ports: &mut dyn FnMut() -> [u16; 3]) -> Frame {
        match self.try_frame(g, ports) {
            Ok(f) => f,
            Err(why) => {
                self.end(g, &why);
                Frame::Waited
            }
        }
    }

    fn try_frame(&mut self, g: &mut Machine, ports: &mut dyn FnMut() -> [u16; 3]) -> Result<Frame, String> {
        let now = self.now();
        let (Some(m), Some(line)) = (self.m.as_mut(), self.line.as_mut()) else { return Ok(Frame::None) };
        if m.over.is_some() {
            if let Some(s) = &m.session {
                line.packet(s.packet());
            }
            return Ok(Frame::Waited);
        }
        let until = Instant::now() + SLICE;
        if m.session.is_none() && m.watch.is_none() {
            // Its machine, on its way to the fighter select.
            while Instant::now() < until {
                let Some(mut s) = m.boot.step(g, m.side)? else { continue };
                s.dcs = m.dcs.take();
                if let Some(d) = s.dcs.as_mut() {
                    hush(d);
                }
                if m.watching {
                    let mut w = net::Watch::new(s);
                    m.tape.drain(..).for_each(|p| w.receive(&p));
                    m.watch = Some(w);
                } else {
                    m.session = Some(s);
                }
                break;
            }
            return Ok(Frame::Waited);
        }
        let stopped = |e| format!("The match stopped: {e:?}");
        let step = if let Some(w) = m.watch.as_mut() {
            if w.torn {
                return Err("The fight being watched broke off.".into());
            }
            w.step(g, || Instant::now() < until).map_err(stopped)?
        } else {
            let Some(s) = m.session.as_mut() else { return Ok(Frame::Waited) };
            let mut read = || {
                let [a, b, c] = ports();
                (!a & 0x7f) | (!b & 7) << 7 | if c & 4 == 0 { input::START } else { 0 }
            };
            let r = s.step(g, now, &mut read).map_err(stopped)?;
            line.packet(s.packet());
            if let Some(f) = s.desync {
                eprintln!("online: out of step at frame {f}");
                return Err("The two games fell out of step.".into());
            }
            // (Player 1's side sends what those who watch need.)
            while m.side == 0 {
                let Some(t) = s.tape(matches!(r, net::Step::Over(_))) else { break };
                line.binary(t);
            }
            r
        };
        match step {
            net::Step::Ran => Ok(Frame::Ran),
            net::Step::Waited => Ok(Frame::Waited),
            net::Step::Over(w) => {
                m.over = Some(Instant::now());
                let (watching, won) = (m.watching, w == m.side as i32 % 2);
                self.last = if w < 0 { "A draw.".into() } else if won { "You won!".into() } else { format!("{} won.", m.name) };
                if !watching {
                    self.say(format!("{{\"t\":\"result\",\"w\":{w}}}"));
                }
                self.open(g);
                if !watching {
                    let last = std::mem::take(&mut self.last);
                    self.lobby.say(&last, false);
                }
                Ok(Frame::Waited)
            }
        }
    }

    /// What the match has to say at the picture's foot.
    pub fn note(&self) -> Option<String> {
        let m = self.m.as_ref().filter(|m| m.over.is_none())?;
        if m.sure.is_some_and(|t| t.elapsed() < SURE) {
            return Some("Escape again leaves the match".into());
        }
        if let Some(w) = &m.watch {
            return Some(if w.behind() > 90 { format!("{}: catching up", m.name) } else { format!("Watching {} (Escape leaves)", m.name) });
        }
        if !m.mate.is_empty() && m.from.elapsed() < Duration::from_secs(10) {
            return Some(format!("You and {} against {}", m.mate, m.name));
        }
        if m.solo && m.from.elapsed() < Duration::from_secs(10) {
            return Some(format!("Your team is you: both fighters are yours. Against {}", m.name));
        }
        if m.watching || m.from.elapsed() < Duration::from_secs(6) {
            return Some(if m.watching { format!("Watching {}", m.name) } else { format!("Fighting {}. You are player {}", m.name, m.side + 1) } );
        }
        let quiet = m.quiet();
        if !m.mate.is_empty() {
            let who = if m.session.as_ref()?.driving() { "You have".to_string() } else { format!("{} has", m.mate) };
            return Some(if quiet > Duration::from_millis(1500) { "Waiting for a player".into() } else { format!("{who} the controls") });
        }
        let (ping, by) = (m.session.as_ref()?.stats.ping, if self.line.as_ref()?.is_direct() { "" } else { " (by the server)" });
        Some(if quiet > Duration::from_millis(1500) { format!("Waiting for {}", m.name) } else { format!("{} {ping:.0} ms{by}", m.name) })
    }

    /// The session's frame and checksums agreed (for checks).
    pub fn stats(&self) -> Option<(net::Stats, bool)> {
        let m = self.m.as_ref()?;
        Some((m.session.as_ref()?.stats, self.line.as_ref()?.is_direct()))
    }
}

/// Everything stops (the game's sound_send 0).
fn hush(d: &mut Dcs) {
    d.write_latch(0);
    d.write_latch(0);
}

fn seen_news(id: i32) {
    if let Some(p) = crate::config("news.txt") {
        let _ = std::fs::write(p, id.to_string());
    }
}

/// Asks the site what is new, now and then. (UMK3_NEWS: another place, or
/// empty: not at all.)
fn watch_news() -> std::sync::mpsc::Receiver<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let url = std::env::var("UMK3_NEWS").unwrap_or_else(|_| NEWS.into());
    if !url.is_empty() {
        let _ = std::thread::Builder::new().name("news".into()).spawn(move || {
            let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(20))).build().into();
            loop {
                let got = agent.get(&url).call().ok().and_then(|mut r| r.body_mut().with_config().limit(65536).read_to_string().ok());
                if got.is_some_and(|t| tx.send(t).is_err()) {
                    return;
                }
                std::thread::sleep(Duration::from_secs(900));
            }
        });
    }
    rx
}

/// The player's name and face, kept.
fn kept() -> (String, i32) {
    let text = crate::config("player.txt").and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let mut l = text.lines();
    let name = l.next().unwrap_or("").to_string();
    let any = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_millis() as i32 % 22);
    (name, l.next().and_then(|f| f.parse().ok()).unwrap_or(any))
}

fn keep(name: &str, face: i32) {
    let Some(p) = crate::config("player.txt") else { return };
    if let Err(e) = std::fs::write(&p, format!("{name}\n{face}\n")) {
        eprintln!("{}: {e}", p.display());
    }
}
