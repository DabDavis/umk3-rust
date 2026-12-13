//! The online lobby, as the game would have it: a name, the rooms there
//! are, who is here, a room's line of fighters, chat. It is drawn with the
//! game's own art ([`art`]) into a picture of the game's size, which the
//! host shows in place of the game's (and under the same filter).
//!
//! Nothing here knows the network: the host hands over the server's
//! messages ([`Lobby::message`]; server/server.js has them all) and sends
//! what is in [`Lobby::out`]: messages for the server as they are, and
//! those with a "do" for the host itself ("hi", "close", "name", "invite";
//! "update": to the newer build, "seen": what is new was read).

pub mod art;
pub mod json;
mod news;

use art::{Art, Canvas, Font, Rgb, FACES, H};
use json::{quote, Json};

const WHITE: Rgb = [232, 232, 240];
const DIM: Rgb = [146, 150, 178];
const GOLD: Rgb = [248, 200, 56];
const RED: Rgb = [248, 72, 56];
const GREEN: Rgb = [96, 224, 96];
const BLUE: Rgb = [136, 168, 255];

/// Sounds: the cursor, a choice (the menu's).
const MOVE: u32 = 0x6E;
const CHOOSE: u32 = 0x6F;
/// How long a note stays (ms).
const NOTE_MS: f64 = 7000.0;
const CHAT_KEPT: usize = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Name,
    Rooms,
    Players,
    /// A new room's settings, or (true) those of the one we host.
    Setup(bool),
    Room,
    Kick,
    /// What is new.
    News,
}

/// What the cursor can be on.
#[derive(Clone, PartialEq, Debug)]
enum Item {
    Name,
    Face,
    Next,
    Back,
    Find,
    Create,
    Code,
    Profile,
    Card(String),
    RoomName,
    Pass,
    Seats,
    Mode,
    Listed,
    Done,
    Ready,
    /// Teams: to the other team.
    Team,
    Sit,
    Watch,
    Chat,
    Invite,
    Settings,
    Kick,
    Member(i32),
    Leave,
    Update,
}

#[derive(Clone, PartialEq, Debug)]
enum What {
    Name,
    Code,
    RoomName,
    Pass,
    /// The password of the room of that code.
    Key(String),
    Chat,
}

struct Typing {
    what: What,
    text: String,
    max: usize,
}

/// What a pad, a key or the pointer means here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Press {
    Up,
    Down,
    Left,
    Right,
    Go,
    Back,
    Chat,
    Players,
}

struct RoomCard {
    code: String,
    name: String,
    host: String,
    face: usize,
    n: i32,
    max: i32,
    mode: i32,
    lock: bool,
    fight: bool,
    ok: bool,
}

struct Player {
    name: String,
    face: usize,
    whereabouts: i32,
    room: String,
}

struct Member {
    id: i32,
    name: String,
    face: usize,
    ready: bool,
    sit: bool,
    ms: i32,
    wins: i32,
}

struct Room {
    code: String,
    name: String,
    pass: String,
    mode: i32,
    max: i32,
    listed: bool,
    host: i32,
    me: i32,
    fight: bool,
    /// When the countdown ends (ms).
    count: Option<f64>,
    up: Vec<i32>,
    line: Vec<Member>,
}

impl Room {
    fn member(&self, id: i32) -> Option<&Member> {
        self.line.iter().find(|m| m.id == id)
    }
    fn mine(&self) -> Option<&Member> {
        self.member(self.me)
    }
}

/// Who said it (nobody: the server), and what.
type Said = (String, String);

struct Draft {
    name: String,
    pass: String,
    max: i32,
    mode: i32,
    listed: bool,
}

impl Default for Draft {
    fn default() -> Self {
        Draft { name: String::new(), pass: String::new(), max: 4, mode: 0, listed: true }
    }
}

pub struct Lobby {
    /// It is shown, and has the controls.
    pub open: bool,
    /// For the host (see above).
    pub out: Vec<String>,
    /// The game's sounds to play.
    pub beeps: Vec<u32>,
    art: Option<Art>,
    canvas: Canvas,
    page: Page,
    sel: Item,
    /// The server is there; it knows us.
    online: bool,
    known: bool,
    name: String,
    face: usize,
    /// The room to go into as soon as it does.
    invited: Option<String>,
    note: Option<(String, bool, f64)>,
    rooms: Vec<RoomCard>,
    players: Vec<Player>,
    count: i32,
    main: Vec<Said>,
    chat: Vec<Said>,
    /// Lines of chat scrolled back.
    back: usize,
    room: Option<Room>,
    draft: Draft,
    typing: Option<Typing>,
    news: news::News,
    /// What is told of it, and whether the lobby was there before.
    telling: Option<(news::Tell, bool)>,
    /// The first of the list's rows shown.
    first: usize,
    hits: Vec<([i32; 4], Item)>,
    /// The time (ms): the host's to set before a message or a note.
    pub now: f64,
}

fn clamp_face(n: i32) -> usize {
    (n.max(0) as usize).min(FACES.len() - 1)
}

fn printable(s: &str) -> String {
    s.chars().filter(|c| (' '..='~').contains(c)).collect()
}

impl Lobby {
    /// For a picture `w` wide.
    pub fn new(w: usize) -> Lobby {
        Lobby {
            open: false,
            out: vec![],
            beeps: vec![],
            art: None,
            canvas: Canvas::new(w),
            page: Page::Rooms,
            sel: Item::Find,
            online: false,
            known: false,
            name: String::new(),
            face: 18,
            invited: None,
            note: None,
            rooms: vec![],
            players: vec![],
            count: 0,
            main: vec![],
            chat: vec![],
            back: 0,
            room: None,
            draft: Draft::default(),
            typing: None,
            news: Default::default(),
            telling: None,
            first: 0,
            hits: vec![],
            now: 0.0,
        }
    }

    /// Whether [`Lobby::dress`] is still to be called.
    pub fn bare(&self) -> bool {
        self.art.is_none()
    }

    /// Its art, from the ROMs.
    pub fn dress(&mut self, rom: &[u16], gfx: &[u8]) {
        self.art = Some(Art::new(rom, gfx));
    }

    /// Opens it, for `name` (empty: asks) with `face`, on the way to room
    /// `code` (empty: none).
    pub fn open(&mut self, name: &str, face: i32, code: &str) {
        self.open = true;
        self.typing = None;
        self.telling = None;
        if self.name.is_empty() {
            self.name = printable(name).to_uppercase();
            self.face = clamp_face(face);
        }
        if !code.is_empty() {
            self.invited = Some(code.into());
        }
        let page = match () {
            _ if self.room.is_some() => Page::Room,
            _ if self.name.is_empty() => Page::Name,
            _ => Page::Rooms,
        };
        self.turn(page);
        self.greet();
    }

    /// This build's newest entry.
    pub fn news_own() -> i32 {
        news::News::own()
    }

    /// The player last read what was new up to entry `seen`.
    pub fn news_seen(&mut self, seen: i32) {
        self.news.seen(seen);
    }

    /// The site's copy of what is new; `native`: for the window.
    pub fn news_live(&mut self, text: &str, native: bool) {
        self.news.live(text, native);
    }

    /// Whether there is something new to tell, and nothing under way.
    pub fn has_news(&self) -> bool {
        let busy = self.open && (self.page == Page::News || self.room.is_some() || self.typing.is_some());
        self.news.next.is_some() && !busy
    }

    /// Tells it, over whatever there is.
    pub fn show_news(&mut self) {
        let Some(t) = self.news.take() else { return };
        if !t.update {
            self.out.push(format!("{{\"do\":\"seen\",\"id\":{}}}", t.id));
        }
        self.telling = Some((t, self.open));
        self.open = true;
        self.turn(Page::News);
        self.beep(CHOOSE);
    }

    /// The server is there, or is not.
    pub fn connected(&mut self, on: bool) {
        self.online = on;
        self.known = false;
        if on {
            self.greet();
            return;
        }
        (self.rooms, self.players, self.count) = (vec![], vec![], 0);
        if (self.room.take().is_some() || self.page == Page::Room) && self.page != Page::News {
            self.turn(Page::Rooms);
        }
    }

    /// Something to say in the footer.
    pub fn say(&mut self, text: &str, bad: bool) {
        self.note = (!text.is_empty()).then(|| (printable(text), bad, self.now + NOTE_MS));
    }

    fn greet(&mut self) {
        if self.online && !self.name.is_empty() && self.page != Page::Name {
            self.out.push(format!("{{\"do\":\"hi\",\"name\":{},\"face\":{}}}", quote(&self.name), self.face));
        }
    }

    fn send(&mut self, s: impl Into<String>) {
        if self.online {
            self.out.push(s.into());
        } else {
            self.say("The online server cannot be reached.", true);
        }
    }

    // ------------------------------------------------------- the server

    /// A message from the server.
    pub fn message(&mut self, text: &str) {
        let Some(m) = Json::parse(text) else { return };
        match m.str("t").as_str() {
            "hi" => {
                self.name = printable(&m.str("name"));
                self.known = true;
                if let Some(code) = self.invited.take() {
                    self.send(format!("{{\"t\":\"join\",\"code\":{}}}", quote(&code)));
                }
            }
            "lobby" => {
                self.count = m.num("online");
                self.rooms = m
                    .list("rooms")
                    .iter()
                    .map(|r| RoomCard {
                        code: r.str("code"),
                        name: printable(&r.str("name")),
                        host: printable(&r.str("host")),
                        face: clamp_face(r.num("face")),
                        n: r.num("n"),
                        max: r.num("max"),
                        mode: r.num("mode"),
                        lock: r.bool("lock"),
                        fight: r.bool("fight"),
                        ok: r.bool("ok"),
                    })
                    .collect();
                self.players = m
                    .list("players")
                    .iter()
                    .map(|p| Player { name: printable(&p.str("name")), face: clamp_face(p.num("face")), whereabouts: p.num("where"), room: printable(&p.str("room")) })
                    .collect();
            }
            "room" => {
                let count = m.num("count");
                let room = Room {
                    code: m.str("code"),
                    name: printable(&m.str("name")),
                    pass: m.str("pass"),
                    mode: m.num("mode"),
                    max: m.num("max"),
                    listed: m.bool("listed"),
                    host: m.num("host"),
                    me: m.num("me"),
                    fight: m.bool("fight"),
                    count: (count >= 0).then_some(self.now + count as f64),
                    up: m.list("up").iter().filter_map(|n| if let Json::Num(n) = n { Some(*n as i32) } else { None }).collect(),
                    line: m
                        .list("line")
                        .iter()
                        .map(|p| Member {
                            id: p.num("id"),
                            name: printable(&p.str("name")),
                            face: clamp_face(p.num("face")),
                            ready: p.bool("ready"),
                            sit: p.bool("sit"),
                            ms: p.num("ms"),
                            wins: p.num("wins"),
                        })
                        .collect(),
                };
                // (A host no longer, while it was at the host's pages.)
                let host = room.host == room.me;
                let stay = self.page == Page::News || self.room.is_some() && (self.page == Page::Room || host && matches!(self.page, Page::Kick | Page::Setup(true)));
                self.room = Some(room);
                if !stay {
                    self.typing = None;
                    self.turn(Page::Room);
                    self.note = None;
                }
            }
            "left" => {
                self.room = None;
                if self.page != Page::News {
                    self.turn(Page::Rooms);
                }
                self.say(&m.str("why"), true);
            }
            "chat" => {
                let room = m.bool("room");
                let list = if room { &mut self.chat } else { &mut self.main };
                if m.bool("fresh") {
                    list.clear();
                }
                let lines = m.list("lines");
                list.extend(lines.iter().map(|l| (printable(&l.str("u")), printable(&l.str("x")))));
                let over = list.len().saturating_sub(CHAT_KEPT);
                list.drain(..over);
                if m.bool("fresh") {
                    self.back = 0;
                }
            }
            "err" => {
                self.say(&m.str("m"), true);
                if self.page == Page::News {
                    return;
                }
                if m.has("pass") {
                    self.typing = Some(Typing { what: What::Key(m.str("pass")), text: String::new(), max: 12 });
                }
                if m.has("name") {
                    self.turn(Page::Name);
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------ the controls

    fn turn(&mut self, page: Page) {
        self.page = page;
        self.back = 0;
        self.first = 0;
        self.sel = match page {
            Page::Name => if self.name.is_empty() { Item::Name } else { Item::Next },
            Page::Rooms => Item::Find,
            Page::Setup(_) => Item::Done,
            Page::Room => Item::Ready,
            Page::Players | Page::Kick => Item::Back,
            Page::News => self.items()[0].clone(),
        };
    }

    fn hosting(&self) -> bool {
        self.room.as_ref().is_some_and(|r| r.host == r.me)
    }

    fn items(&self) -> Vec<Item> {
        match self.page {
            Page::Name => vec![Item::Name, Item::Face, Item::Next, Item::Back],
            Page::Rooms => [Item::Find, Item::Create, Item::Code, Item::Profile].into_iter().chain(self.rooms.iter().map(|r| Item::Card(r.code.clone()))).collect(),
            Page::Players => vec![Item::Back],
            Page::News if self.telling.as_ref().is_some_and(|t| t.0.update) => vec![Item::Update, Item::Back],
            Page::News => vec![Item::Back],
            Page::Setup(_) => vec![Item::RoomName, Item::Pass, Item::Seats, Item::Mode, Item::Listed, Item::Done, Item::Back],
            Page::Room => {
                let mut v = vec![Item::Ready, Item::Sit, Item::Chat, Item::Invite];
                if let Some(r) = &self.room {
                    if r.mode == 2 {
                        v.insert(1, Item::Team);
                    }
                    if r.fight {
                        v.insert(0, Item::Watch);
                    }
                }
                if self.hosting() {
                    v.extend([Item::Settings, Item::Kick]);
                }
                v.push(Item::Leave);
                v
            }
            Page::Kick => {
                let r = self.room.as_ref();
                let mut v: Vec<Item> = r.iter().flat_map(|r| r.line.iter().filter(|m| m.id != r.me).map(|m| Item::Member(m.id))).collect();
                v.push(Item::Back);
                v
            }
        }
    }

    /// The cursor on something that is there.
    fn settle(&mut self) {
        let items = self.items();
        if !items.contains(&self.sel) {
            self.sel = items[if self.page == Page::Kick { items.len() - 1 } else { 0 }].clone();
        }
    }

    /// A pad, or a key that does the same.
    pub fn press(&mut self, p: Press) {
        if self.typing.is_some() {
            return self.spell(p);
        }
        self.settle();
        let items = self.items();
        let at = items.iter().position(|i| *i == self.sel).unwrap_or(0);
        let grid = self.page == Page::Rooms && at < 4;
        let n = items.len();
        let to = match p {
            Press::Go => return self.act(Press::Go),
            Press::Back => return self.leave_page(),
            Press::Chat => return self.start_chat(),
            Press::Players => {
                if matches!(self.page, Page::Rooms | Page::Players) {
                    self.beep(MOVE);
                    self.turn(if self.page == Page::Rooms { Page::Players } else { Page::Rooms });
                }
                return;
            }
            Press::Left | Press::Right if grid => at ^ 1,
            Press::Right if matches!(self.sel, Item::Sit | Item::Settings) => at + 1,
            Press::Left if matches!(self.sel, Item::Chat | Item::Kick) => at - 1,
            Press::Left | Press::Right => return self.act(p),
            Press::Up if self.page == Page::Rooms && at == 4 => 2,
            Press::Down if grid && at >= 2 => if n > 4 { 4 } else { at - 2 },
            Press::Down if grid => at + 2,
            Press::Up if grid && at >= 2 => at - 2,
            Press::Up if grid => n - 1 - if n == 4 { 1 - at } else { 0 },
            Press::Down => (at + 1) % n,
            Press::Up => (at + n - 1) % n,
        };
        if to != at {
            self.sel = items[to].clone();
            self.note = None;
            self.beep(MOVE);
        }
    }

    fn beep(&mut self, n: u32) {
        if self.beeps.len() < 4 {
            self.beeps.push(n);
        }
    }

    fn leave_page(&mut self) {
        self.beep(MOVE);
        self.note = None;
        match self.page {
            Page::Name if self.known => {
                self.turn(Page::Rooms);
            }
            Page::Name | Page::Rooms => {
                self.open = false;
                (self.known, self.online) = (false, false);
                (self.room, self.rooms, self.players) = (None, vec![], vec![]);
                self.out.push("{\"do\":\"close\"}".into());
            }
            // (Where it was; or the game.)
            Page::News => {
                if self.telling.take().is_some_and(|t| t.1) {
                    self.turn(match () {
                        _ if self.room.is_some() => Page::Room,
                        _ if self.known => Page::Rooms,
                        _ => Page::Name,
                    });
                } else {
                    self.turn(Page::Rooms);
                    self.open = false;
                }
            }
            Page::Players | Page::Setup(false) => self.turn(Page::Rooms),
            Page::Setup(true) | Page::Kick => self.turn(Page::Room),
            Page::Room => {
                self.send("{\"t\":\"leave\"}");
                self.room = None;
                self.turn(Page::Rooms);
            }
        }
    }

    fn start_chat(&mut self) {
        if !matches!(self.page, Page::Rooms | Page::Room) {
            return;
        }
        self.back = 0;
        self.typing = Some(Typing { what: What::Chat, text: String::new(), max: 120 });
    }

    /// Go, left or right, on what the cursor is on.
    fn act(&mut self, p: Press) {
        self.settle();
        let go = p == Press::Go;
        let by = if p == Press::Left { -1 } else { 1 };
        let item = self.sel.clone();
        let values = matches!(item, Item::Face | Item::Seats | Item::Mode | Item::Listed);
        if !go && !values {
            return;
        }
        self.beep(if go && !values { CHOOSE } else { MOVE });
        self.note = None;
        let type_in = |what, text: &str, max| Some(Typing { what, text: text.into(), max });
        match item {
            Item::Name => self.typing = type_in(What::Name, &self.name, 12),
            Item::Face => self.face = (self.face as i32 + by).rem_euclid(FACES.len() as i32) as usize,
            Item::Next => {
                if self.name.trim().is_empty() {
                    self.typing = type_in(What::Name, "", 12);
                    return;
                }
                self.out.push(format!("{{\"do\":\"name\",\"name\":{},\"face\":{}}}", quote(&self.name), self.face));
                self.turn(Page::Rooms);
                self.greet();
            }
            Item::Back | Item::Leave => self.leave_page(),
            Item::Update => {
                self.out.push("{\"do\":\"update\"}".into());
                self.leave_page();
            }
            Item::Find => self.send("{\"t\":\"quick\"}"),
            Item::Create => {
                if self.draft.name.is_empty() {
                    self.draft.name = format!("{}'S ROOM", self.name);
                }
                self.turn(Page::Setup(false));
            }
            Item::Code => self.typing = type_in(What::Code, "", 4),
            Item::Profile => self.turn(Page::Name),
            Item::Card(code) => self.send(format!("{{\"t\":\"join\",\"code\":{}}}", quote(&code))),
            Item::RoomName => self.typing = type_in(What::RoomName, &self.draft.name, 24),
            Item::Pass => self.typing = type_in(What::Pass, &self.draft.pass, 12),
            Item::Seats => {
                // (Teams are four.)
                let least = if self.draft.mode == 2 { 4 } else { 2 };
                self.draft.max = (self.draft.max - least + by).rem_euclid(9 - least) + least;
            }
            Item::Mode => {
                self.draft.mode = (self.draft.mode + by).rem_euclid(3);
                if self.draft.mode == 2 {
                    self.draft.max = self.draft.max.max(4);
                }
            }
            Item::Listed => self.draft.listed ^= true,
            Item::Done => {
                let d = &self.draft;
                let t = if self.page == Page::Setup(true) { "set" } else { "create" };
                let s = format!("{{\"t\":\"{t}\",\"name\":{},\"pass\":{},\"max\":{},\"mode\":{},\"listed\":{}}}", quote(&d.name), quote(&d.pass), d.max, d.mode, d.listed);
                self.send(s);
                if self.page == Page::Setup(true) {
                    self.turn(Page::Room);
                }
            }
            Item::Ready => {
                let on = self.room.as_ref().and_then(|r| r.mine()).is_some_and(|m| m.ready);
                self.send(format!("{{\"t\":\"ready\",\"on\":{}}}", !on));
            }
            Item::Sit => {
                let on = self.room.as_ref().and_then(|r| r.mine()).is_some_and(|m| m.sit);
                self.send(format!("{{\"t\":\"sit\",\"on\":{}}}", !on));
            }
            Item::Team => self.send("{\"t\":\"team\"}"),
            Item::Watch => self.send("{\"t\":\"watch\",\"on\":true}"),
            Item::Chat => self.start_chat(),
            Item::Invite => {
                if let Some(r) = &self.room {
                    self.out.push(format!("{{\"do\":\"invite\",\"code\":{}}}", quote(&r.code)));
                }
            }
            Item::Settings => {
                if let Some(r) = &self.room {
                    self.draft = Draft { name: r.name.clone(), pass: r.pass.clone(), max: r.max, mode: r.mode, listed: r.listed };
                    self.turn(Page::Setup(true));
                }
            }
            Item::Kick => self.turn(Page::Kick),
            Item::Member(id) => {
                self.send(format!("{{\"t\":\"kick\",\"id\":{id}}}"));
                self.turn(Page::Room);
            }
        }
    }

    /// The text being typed is done.
    fn typed(&mut self) {
        let Some(t) = self.typing.take() else { return };
        let text = t.text.trim().to_string();
        match t.what {
            What::Name => {
                if !text.is_empty() {
                    self.name = text;
                    self.sel = Item::Next;
                }
            }
            What::Code if text.len() == 4 => self.send(format!("{{\"t\":\"join\",\"code\":{}}}", quote(&text))),
            What::Code => {}
            What::RoomName => self.draft.name = text,
            What::Pass => self.draft.pass = text,
            What::Key(code) => {
                if !text.is_empty() {
                    self.send(format!("{{\"t\":\"join\",\"code\":{},\"pass\":{}}}", quote(&code), quote(&text)));
                }
            }
            What::Chat => {
                if !text.is_empty() {
                    self.send(format!("{{\"t\":\"chat\",\"text\":{}}}", quote(&text)));
                }
            }
        }
        self.beep(CHOOSE);
    }

    /// A pad's letters, as for the high scores: up and down the last one,
    /// right the next, left back.
    fn spell(&mut self, p: Press) {
        const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .!?-'";
        let Some(t) = self.typing.as_mut() else { return };
        match p {
            Press::Go => return self.typed(),
            Press::Back => self.typing = None,
            Press::Left => drop(t.text.pop()),
            Press::Right => {
                if t.text.len() < t.max {
                    t.text.push('A');
                }
            }
            Press::Up | Press::Down => {
                let n = LETTERS.len();
                let to = match t.text.pop() {
                    Some(c) => {
                        let at = LETTERS.iter().position(|&l| l as char == c.to_ascii_uppercase()).unwrap_or(0);
                        (at + if p == Press::Up { 1 } else { n - 1 }) % n
                    }
                    None => 0,
                };
                t.text.push(LETTERS[to] as char);
            }
            _ => {}
        }
    }

    /// Whether a keyboard is wanted: a name, a room's key or a chat line being
    /// typed, or the name page (where typing starts a name). Android's
    /// keyboard comes up for it.
    pub fn wants_text(&self) -> bool {
        self.open && (self.typing.is_some() || self.page == Page::Name)
    }

    /// A key: its code and what it types (KeyboardEvent's). True if it
    /// means something here.
    pub fn key(&mut self, code: &str, key: &str) -> bool {
        let letter = key.chars().next().filter(|c| key.len() == 1 && (' '..='~').contains(c));
        if let Some(t) = self.typing.as_mut() {
            match (code, letter) {
                ("Enter" | "NumpadEnter", _) => self.typed(),
                ("Escape", _) => self.typing = None,
                ("Backspace", _) => drop(t.text.pop()),
                (_, Some(c)) => {
                    if t.text.len() < t.max {
                        t.text.push(if t.what == What::Chat { c } else { c.to_ascii_uppercase() });
                    }
                }
                _ => return false,
            }
            return true;
        }
        let p = match code {
            "ArrowUp" => Press::Up,
            "ArrowDown" => Press::Down,
            "ArrowLeft" => Press::Left,
            "ArrowRight" => Press::Right,
            "Enter" | "NumpadEnter" => Press::Go,
            "Escape" => Press::Back,
            "PageUp" | "PageDown" => {
                self.scroll(if code == "PageUp" { 4 } else { -4 });
                return true;
            }
            _ if self.page == Page::Name => {
                // (Typing is enough to change the name.)
                let Some(c) = letter.filter(|c| *c != ' ') else { return false };
                self.sel = Item::Name;
                self.typing = Some(Typing { what: What::Name, text: c.to_ascii_uppercase().to_string(), max: 12 });
                return true;
            }
            "Backspace" => Press::Back,
            "KeyT" | "Space" => Press::Chat,
            "KeyP" => Press::Players,
            _ => return false,
        };
        self.press(p);
        true
    }

    fn scroll(&mut self, by: i32) {
        self.back = (self.back as i32 + by).max(0) as usize;
    }

    /// The pointer at column `x`, row `y` of the picture (moved, or
    /// pressed), or its wheel turned by `wheel`.
    pub fn point(&mut self, x: f64, y: f64, pressed: bool, wheel: i32) {
        if wheel != 0 {
            let list = match self.page {
                Page::Rooms => x < self.split() as f64,
                Page::Players => true,
                _ => false,
            };
            if list {
                let rows = if self.page == Page::Rooms { self.rooms.len() } else { self.players.len() };
                self.first = (self.first as i32 - wheel.signum()).clamp(0, rows.saturating_sub(1) as i32) as usize;
            } else {
                self.scroll(wheel.signum() * 2);
            }
            return;
        }
        if self.typing.is_some() {
            return;
        }
        let hit = self.hits.iter().find(|h| {
            let [hx, hy, hw, hh] = h.0.map(|v| v as f64);
            x >= hx && y >= hy && x < hx + hw && y < hy + hh
        });
        let Some((r, item)) = hit.cloned() else { return };
        if self.sel != item {
            self.sel = item.clone();
            self.beep(MOVE);
        }
        if pressed {
            // (A value's left half steps it down.)
            let left = item == Item::Face && x < (r[0] + r[2] / 2) as f64;
            self.act(if left { Press::Left } else { Press::Go });
        }
    }

    // ------------------------------------------------------- the picture

    /// The right column's left edge.
    fn split(&self) -> i32 {
        12 + (self.canvas.w - 18) * 3 / 5
    }

    /// The picture at `now` (ms), RGBA.
    pub fn picture(&mut self, now: f64) -> &[u8] {
        self.now = now;
        self.settle();
        self.hits.clear();
        if self.note.as_ref().is_some_and(|n| n.2 < now) {
            self.note = None;
        }
        let Some(art) = self.art.take() else { return &self.canvas.px };
        let w = self.canvas.w;
        let mut cv = std::mem::replace(&mut self.canvas, Canvas { w, px: vec![] });
        cv.portal(&art, (now / 9000.0 % std::f64::consts::TAU) as f32);
        match self.page {
            Page::Name => self.draw_name(&art, &mut cv),
            Page::Rooms => self.draw_rooms(&art, &mut cv),
            Page::Players => self.draw_players(&art, &mut cv),
            Page::Setup(edit) => self.draw_setup(&art, &mut cv, edit),
            Page::Room | Page::Kick => self.draw_room(&art, &mut cv),
            Page::News => self.draw_news(&art, &mut cv),
        }
        self.draw_typing(&art, &mut cv);
        self.draw_footer(&art, &mut cv);
        self.canvas = cv;
        self.art = Some(art);
        &self.canvas.px
    }

    fn header(&self, a: &Art, cv: &mut Canvas, title: &str, right: &str) {
        let w = cv.w;
        cv.slab(a, 6, 4, w - 12, 32, false);
        cv.image(&a.dragon, 13, 6);
        cv.text(a, Font::Big, 54, 11, title, true);
        let room = w - 28 - 54 - a.width(Font::Big, title) - 12;
        let right = a.cut(Font::Mid, right, room);
        cv.text(a, Font::Mid, w - 16 - a.width(Font::Mid, &right), 14, &right, false);
    }

    fn draw_footer(&self, a: &Art, cv: &mut Canvas) {
        let y = H - 12;
        if let Some((text, bad, _)) = &self.note {
            let text = a.cut(Font::Small, text, cv.w - 20);
            return cv.small(a, 10, y, &text, if *bad { RED } else { GOLD });
        }
        if !self.online && self.page != Page::News {
            return cv.small(a, 10, y, "CONNECTING..", GOLD);
        }
        let hints: &str = match (&self.typing, self.page) {
            (Some(_), _) => "ENTER: DONE    ESC: BACK    PAD: UP, DOWN, RIGHT TO SPELL",
            (_, Page::Rooms) => "ENTER: CHOOSE   SPACE OR T: CHAT   P: PLAYERS   ESC: BACK",
            (_, Page::Room) => "ENTER: CHOOSE    SPACE OR T: CHAT    ESC: LEAVE",
            (_, Page::Players) => "P OR ESC: BACK",
            (_, Page::Name | Page::Setup(_)) => "ENTER: CHOOSE    LEFT, RIGHT: CHANGE    ESC: BACK",
            _ => "ENTER: CHOOSE    ESC: BACK",
        };
        cv.small(a, 10, y, &a.cut(Font::Small, hints, cv.w - 20), DIM);
    }

    /// A button with its words in the middle.
    fn button(&mut self, a: &Art, cv: &mut Canvas, r: [i32; 4], item: Item, label: &str) {
        let on = self.sel == item && self.typing.is_none();
        cv.card(a, r[0], r[1], r[2], r[3], on);
        if a.width(Font::Mid, label) < r[2] - 6 {
            cv.text_mid(a, Font::Mid, r[0], r[2], r[1] + (r[3] - 10) / 2, label, on);
        } else {
            cv.small_mid(a, r[0], r[2], r[1] + (r[3] - 8) / 2, label, if on { RED } else { WHITE });
        }
        self.hits.push((r, item));
    }

    /// A row with a name and a value.
    fn row(&mut self, a: &Art, cv: &mut Canvas, r: [i32; 4], item: Item, label: &str, value: &str) {
        let on = self.sel == item && self.typing.is_none();
        cv.card(a, r[0], r[1], r[2], r[3], on);
        let y = r[1] + (r[3] - 10) / 2;
        cv.text(a, Font::Mid, r[0] + 8, y, label, on);
        let v = a.cut(Font::Mid, value, r[2] - 28 - a.width(Font::Mid, label));
        cv.text(a, Font::Mid, r[0] + r[2] - 8 - a.width(Font::Mid, &v), y, &v, true);
        self.hits.push((r, item));
    }

    fn draw_news(&mut self, a: &Art, cv: &mut Canvas) {
        let Some((t, before)) = self.telling.take() else { return };
        self.header(a, cv, if t.update { "NEW VERSION" } else { "WHAT'S NEW" }, "");
        let w = (cv.w - 12).min(440);
        let (x, y, h) = ((cv.w - w) / 2, 41, H - 16 - 41);
        cv.window(a, x, y, w, h, if t.update { "IN THE UPDATE" } else { "SINCE YOU LAST PLAYED" });
        let by = y + h - 32;
        let mut ly = y + 22;
        'all: for l in &t.lines {
            for (n, l) in a.wrap(Font::Small, l, w - 36).into_iter().enumerate() {
                if ly > by - 12 {
                    break 'all;
                }
                if n == 0 {
                    cv.small(a, x + 12, ly, "-", RED);
                }
                cv.small(a, x + 22, ly, &l, WHITE);
                ly += 11;
            }
            ly += 5;
        }
        let half = (w - 28) / 2;
        if t.update {
            self.button(a, cv, [x + 10, by, half, 22], Item::Update, "UPDATE NOW");
            self.button(a, cv, [x + 18 + half, by, half, 22], Item::Back, "LATER");
        } else {
            self.button(a, cv, [x + 10, by, w - 20, 22], Item::Back, "FIGHT!");
        }
        self.telling = Some((t, before));
    }

    fn draw_name(&mut self, a: &Art, cv: &mut Canvas) {
        self.header(a, cv, "NAME ENTRY", "");
        let w = 290;
        let (x, y) = ((cv.w - w) / 2, 52);
        cv.window(a, x, y, w, 170, "ENTER YOUR NAME");
        // The face, as the select screen has it.
        let (fx, fy) = (x + 18, y + 30);
        let on = self.sel == Item::Face && self.typing.is_none();
        cv.image(&a.faces[self.face], fx, fy);
        cv.frame(fx - 3, fy - 3, 54, 65, 3, if on { [224, 24, 16] } else { [70, 72, 92] });
        cv.small_mid(a, fx - 14, 76, fy + 67, FACES[self.face].0, if on { GOLD } else { DIM });
        if on {
            cv.text(a, Font::Mid, fx - 12, fy + 24, "-", true);
            cv.text(a, Font::Mid, fx + 52, fy + 24, "-", true);
        }
        self.hits.push(([fx - 3, fy - 3, 54, 65], Item::Face));
        let bx = fx + 78;
        let bw = x + w - 16 - bx;
        let mut name = self.name.clone();
        let typing = self.typing.as_ref().is_some_and(|t| t.what == What::Name);
        if let Some(t) = self.typing.as_ref().filter(|_| typing) {
            name = format!("{}{}", t.text, if self.now / 300.0 % 2.0 < 1.0 { "_" } else { "" });
        }
        let on = self.sel == Item::Name || typing;
        cv.card(a, bx, fy, bw, 32, on);
        let f = if a.width(Font::Big, &name) < bw - 12 { Font::Big } else { Font::Mid };
        cv.text_mid(a, f, bx, bw, fy + if f == Font::Big { 8 } else { 11 }, &name, true);
        self.hits.push(([bx, fy, bw, 32], Item::Name));
        self.button(a, cv, [bx, fy + 46, bw, 20], Item::Next, "NEXT");
        self.button(a, cv, [bx, fy + 72, bw, 20], Item::Back, "BACK");
        cv.small_mid(a, x, w, y + 150, "YOUR FACE: LEFT AND RIGHT", DIM);
    }

    fn mode(mode: i32) -> &'static str {
        ["1 ON 1", "2 ON 2", "2 ON 2 TEAMS"][mode.clamp(0, 2) as usize]
    }

    /// A list's first row shown, so that row `at` (if any) is, of `n` in
    /// `rows` rows.
    fn rolled(&mut self, at: Option<usize>, n: usize, rows: usize) -> usize {
        if let Some(at) = at {
            self.first = self.first.min(at).max((at + 1).saturating_sub(rows));
        }
        self.first = self.first.min(n.saturating_sub(rows));
        self.first
    }

    fn draw_rooms(&mut self, a: &Art, cv: &mut Canvas) {
        let name = self.name.clone();
        self.header(a, cv, "KOMBAT LOBBY", &name);
        let (x, x2) = (6, self.split());
        let (w, w2) = (x2 - 6 - x, cv.w - 6 - x2);
        let bw = (w - 6) / 2;
        for (n, (item, label)) in [(Item::Find, "FIND A FIGHT"), (Item::Create, "CREATE ROOM"), (Item::Code, "JOIN BY CODE"), (Item::Profile, "NAME AND FACE")].into_iter().enumerate() {
            let n = n as i32;
            self.button(a, cv, [x + n % 2 * (bw + 6), 41 + n / 2 * 21, bw, 18], item, label);
        }
        let (y, h) = (84, H - 16 - 84);
        cv.window(a, x, y, w, h, &format!("ROOMS ({})", self.rooms.len()));
        let rows = ((h - 24) / 26) as usize;
        let at = self.rooms.iter().position(|r| self.sel == Item::Card(r.code.clone()));
        let first = self.rolled(at, self.rooms.len(), rows);
        if self.rooms.is_empty() {
            let text = if self.known { "NO ROOMS YET: FIND A FIGHT OPENS ONE." } else { "LOOKING FOR ROOMS.." };
            cv.small_mid(a, x, w, y + h / 2, text, DIM);
        }
        let mut hits = vec![];
        for (n, r) in self.rooms.iter().enumerate().skip(first).take(rows) {
            let (cx, cy, cw) = (x + 8, y + 19 + (n - first) as i32 * 26, w - 16);
            let item = Item::Card(r.code.clone());
            let on = self.sel == item && self.typing.is_none();
            cv.card(a, cx, cy, cw, 24, on);
            cv.image(&a.tiny[r.face], cx + 3, cy + 1);
            let state = Self::state(r);
            let sw = a.width(Font::Small, state.0);
            cv.small(a, cx + cw - 5 - sw, cy + 4, state.0, state.1);
            let title = a.cut(Font::Mid, &r.name, cw - 36 - sw);
            cv.text(a, Font::Mid, cx + 25, cy + 3, &title, on);
            let seats = format!("{}/{}", r.n, r.max);
            cv.small_right(a, cx + cw - 5, cy + 14, &seats, WHITE);
            let host = a.cut(Font::Small, &format!("HOST: {}", r.host), cw - 90);
            cv.small(a, cx + 25, cy + 14, &host, DIM);
            cv.small_right(a, cx + cw - 32, cy + 14, Self::mode(r.mode), BLUE);
            hits.push(([cx, cy, cw, 24], item));
        }
        self.hits.extend(hits);
        if self.rooms.len() > first + rows {
            cv.small_right(a, x + w - 9, y + 5, "MORE BELOW", DIM);
        }
        // On the right, what the cursor is on, over the chat.
        let ih = 82;
        cv.window(a, x2, 41, w2, ih, "INFO");
        let lines: Vec<(String, Rgb)> = match (&self.sel, at.map(|i| &self.rooms[i])) {
            (_, Some(r)) => vec![
                (r.name.clone(), GOLD),
                (format!("HOST: {}", r.host), WHITE),
                (format!("KOMBAT: {}", Self::mode(r.mode)), WHITE),
                (format!("PLAYERS: {} OF {}", r.n, r.max), WHITE),
                (Self::state(r).0.into(), Self::state(r).1),
            ],
            (s, _) => {
                let (t, c) = match s {
                    Item::Find => ("INTO THE FIRST ROOM WITH A SEAT, OR A NEW ONE THAT ANYONE CAN JOIN.", WHITE),
                    Item::Create => ("A ROOM OF YOUR OWN. WINNER STAYS, LOSER TO THE END OF THE LINE.", WHITE),
                    Item::Code => ("A FRIEND'S ROOM, BY ITS FOUR LETTERS.", WHITE),
                    _ => ("WHAT THE OTHERS SEE OF YOU.", WHITE),
                };
                a.wrap(Font::Small, t, w2 - 20).into_iter().map(|l| (l, c)).collect()
            }
        };
        for (n, (l, c)) in lines.iter().take(5).enumerate() {
            let l = a.cut(Font::Small, l, w2 - 20);
            cv.small(a, x2 + 10, 63 + n as i32 * 11, &l, *c);
        }
        let online = format!("{} ONLINE", self.count);
        cv.small_right(a, x2 + w2 - 9, 46, &online, GREEN);
        let cy = 41 + ih + 4;
        self.draw_chat(a, cv, [x2, cy, w2, H - 16 - cy], "MAIN CHAT", false);
    }

    fn state(r: &RoomCard) -> (&'static str, Rgb) {
        match () {
            _ if !r.ok => ("OTHER VERSION", RED),
            _ if r.n >= r.max => ("FULL", RED),
            _ if r.lock => ("PASSWORD", GOLD),
            _ if r.fight => ("FIGHTING", GOLD),
            _ => ("OPEN", GREEN),
        }
    }

    fn draw_players(&mut self, a: &Art, cv: &mut Canvas) {
        let title = format!("{} ONLINE", self.count);
        self.header(a, cv, "PLAYERS", &title);
        let w = (cv.w - 12).min(440);
        let (x, y, h) = ((cv.w - w) / 2, 41, H - 16 - 41);
        cv.window(a, x, y, w, h, "WHO IS HERE");
        let rows = ((h - 24) / 25) as usize;
        let first = self.rolled(None, self.players.len(), rows);
        for (n, p) in self.players.iter().skip(first).take(rows).enumerate() {
            let cy = y + 20 + n as i32 * 25;
            cv.image(&a.tiny[p.face], x + 12, cy);
            cv.text(a, Font::Mid, x + 38, cy + 6, &p.name, p.name == self.name);
            let (at, c) = match p.whereabouts {
                0 => ("IN THE LOBBY".into(), DIM),
                k => {
                    let what = if k == 2 { "FIGHTING" } else { "IN A ROOM" };
                    (if p.room.is_empty() { what.to_string() } else { format!("{what}: {}", p.room) }, if k == 2 { GOLD } else { GREEN })
                }
            };
            let at = a.cut(Font::Small, &at, w / 2 - 10);
            cv.small_right(a, x + w - 12, cy + 8, &at, c);
        }
    }

    fn draw_setup(&mut self, a: &Art, cv: &mut Canvas, edit: bool) {
        let name = self.name.clone();
        self.header(a, cv, if edit { "ROOM SETTINGS" } else { "CREATE ROOM" }, &name);
        let (x, x2) = (6, self.split());
        let (w, w2) = (x2 - 6 - x, cv.w - 6 - x2);
        cv.window(a, x, 41, w, H - 16 - 41, "ROOM SETUP");
        let shown = |t: Option<&Typing>, what: What, v: &str, now: f64| match t.filter(|t| t.what == what) {
            Some(t) => format!("{}{}", t.text, if now / 300.0 % 2.0 < 1.0 { "_" } else { " " }),
            None => v.to_string(),
        };
        let d = &self.draft;
        let rows = [
            (Item::RoomName, "NAME", shown(self.typing.as_ref(), What::RoomName, &d.name, self.now)),
            (Item::Pass, "PASSWORD", shown(self.typing.as_ref(), What::Pass, if d.pass.is_empty() { "NONE" } else { &d.pass }, self.now)),
            (Item::Seats, "SEATS", d.max.to_string()),
            (Item::Mode, "KOMBAT", Self::mode(d.mode).into()),
            (Item::Listed, "IN THE LIST", if d.listed { "YES" } else { "NO" }.into()),
        ];
        for (n, (item, label, value)) in rows.into_iter().enumerate() {
            self.row(a, cv, [x + 10, 63 + n as i32 * 22, w - 20, 19], item, label, &value);
        }
        self.button(a, cv, [x + 10, 181, w - 20, 22], Item::Done, if edit { "CHANGE IT" } else { "CREATE" });
        self.button(a, cv, [x + 10, 208, w - 20, 18], Item::Back, "BACK");
        cv.window(a, x2, 41, w2, H - 16 - 41, "HOW IT GOES");
        let d = &self.draft;
        let mut y = 63;
        for (t, c) in [
            (d.name.clone(), GOLD),
            (format!("{} UP TO {} PLAYERS.", ["ONE FIGHTER EACH.", "TWO FIGHTERS EACH.", "TEAMS OF TWO, A FIGHTER EACH."][d.mode.clamp(0, 2) as usize], d.max), WHITE),
            (
                if d.mode == 2 {
                    "THE FIRST FOUR IN LINE FIGHT, TWO AGAINST TWO, ONCE ALL ARE READY: SWITCH TEAM TO CHOOSE A SIDE. WITH ONLY TWO OR THREE, A PLAYER ALONE ON A TEAM PLAYS BOTH ITS FIGHTERS. THE WINNERS STAY, THE LOSERS GO TO THE END."
                } else {
                    "THE FIRST TWO IN LINE FIGHT ONCE BOTH ARE READY. THE WINNER STAYS, THE LOSER GOES TO THE END, THE OTHERS WATCH."
                }
                .into(),
                WHITE,
            ),
            (if d.listed { "ANYONE SEES IT IN THE LIST." } else { "ONLY THOSE WITH ITS CODE FIND IT." }.into(), DIM),
            (if d.pass.is_empty() { "" } else { "IT ASKS FOR THE PASSWORD." }.into(), DIM),
        ] {
            for l in a.wrap(Font::Small, &t, w2 - 20) {
                cv.small(a, x2 + 10, y, &l, c);
                y += 11;
            }
            y += 5;
        }
    }

    /// The two teams who fight next: each side's faces, and under them
    /// the names, green once ready.
    fn draw_teams(&self, a: &Art, cv: &mut Canvas, r: &Room, x: i32, w: i32) {
        let (fw, fh, fy) = (40, 49, 63);
        cv.small(a, x + 12, 54, "TEAM A", BLUE);
        cv.small_right(a, x + w - 12, 54, "TEAM B", BLUE);
        for n in 0..4usize {
            let m = r.up.get(n).and_then(|&id| r.member(id));
            let (right, second) = (n % 2 == 1, n as i32 / 2);
            let left = if right { x + w - 12 - 2 * fw - 6 } else { x + 12 };
            let fx = left + second * (fw + 6);
            cv.image(&m.map_or(&a.nobody, |m| &a.faces[m.face]).scaled(fw, fh), fx, fy);
            let up = m.is_some_and(|m| m.ready || r.fight);
            cv.frame(fx - 2, fy - 2, fw + 4, fh + 4, 2, if up { [64, 200, 64] } else { [70, 72, 92] });
            // (A team of one plays both its fighters.)
            let mate = r.up.get(n ^ 2).and_then(|&id| r.member(id));
            let (name, c) = match m {
                None if mate.is_some() => ("1 PLAYS BOTH".to_string(), DIM),
                None => ("WAITING..".to_string(), DIM),
                Some(m) if m.id == r.me => (m.name.clone(), GOLD),
                Some(m) => (m.name.clone(), if up { GREEN } else { WHITE }),
            };
            cv.small_mid(a, left, 2 * fw + 6, fy + fh + 6 + second * 10, &a.cut(Font::Small, &name, 2 * fw + 12), c);
        }
    }

    fn draw_room(&mut self, a: &Art, cv: &mut Canvas) {
        let Some(r) = self.room.take() else {
            return self.header(a, cv, "GAME LOBBY", "");
        };
        self.header(a, cv, "GAME LOBBY", &format!("{}  {}/{}", r.name, r.line.len(), r.max));
        let (x, x2) = (6, self.split());
        let (w, w2) = (x2 - 6 - x, cv.w - 6 - x2);
        // The two who fight next, as the VS screen has them.
        let vh = 114;
        cv.window(a, x, 41, w, vh, if r.fight { "FIGHTING" } else { "NEXT FIGHT" });
        cv.small_right(a, x + w - 9, 46, &format!("{}  CODE {}", Self::mode(r.mode), r.code), BLUE);
        let teams = r.mode == 2;
        if teams {
            self.draw_teams(a, cv, &r, x, w);
        }
        for n in 0..if teams { 0 } else { 2 } {
            let m = r.up.get(n).and_then(|&id| r.member(id));
            let fx = if n == 0 { x + 28 } else { x + w - 28 - 48 };
            let fy = 65;
            cv.image(m.map_or(&a.nobody, |m| &a.faces[m.face]), fx, fy);
            let edge = match m {
                Some(m) if m.ready || r.fight => [64, 200, 64],
                _ => [70, 72, 92],
            };
            cv.frame(fx - 3, fy - 3, 54, 65, 3, edge);
            let (name, c) = m.map_or(("WAITING..".into(), DIM), |m| (m.name.clone(), if m.id == r.me { GOLD } else { WHITE }));
            cv.small_mid(a, fx - 26, 100, fy + 66, &name, c);
            if let Some(m) = m {
                let (t, c) = match () {
                    _ if r.fight => (String::new(), GOLD),
                    _ if m.ready => ("READY".into(), GREEN),
                    _ if m.wins > 0 => (format!("{} WIN{}", m.wins, if m.wins > 1 { "S" } else { "" }), GOLD),
                    _ => ("NOT READY".into(), RED),
                };
                cv.small_mid(a, fx - 26, 100, fy + 75, &t, c);
            }
        }
        let left = r.count.map(|t| ((t - self.now) / 1000.0).ceil().max(0.0) as i32);
        match left {
            Some(0) => {
                let m = a.fight.scaled(100, 27);
                cv.image(&m, x + (w - 100) / 2, 80)
            }
            Some(n) => cv.text_mid(a, Font::Big, x, w, 84, &n.to_string(), true),
            None => cv.text_mid(a, Font::Big, x, w, 84, "VS", true),
        }
        // The line.
        let ly = 41 + vh + 4;
        let lh = H - 16 - ly;
        let kicking = self.page == Page::Kick;
        cv.window(a, x, ly, w, lh, if kicking { "KICK WHO?" } else { "THE LINE" });
        let mut hits = vec![];
        let shown: Vec<&Member> = if kicking {
            r.line.iter().filter(|m| m.id != r.me).collect()
        } else {
            r.line.iter().filter(|m| !r.up.contains(&m.id)).collect()
        };
        if shown.is_empty() {
            cv.small_mid(a, x, w, ly + lh / 2 + 2, if r.line.len() < 2 { "NOBODY ELSE YET. SEND SOMEONE THE CODE." } else { "NOBODY IS WAITING." }, DIM);
        }
        let cw = (w - 22) / 2;
        for (n, m) in shown.iter().enumerate().take(8) {
            let (cx, cy) = (x + 9 + n as i32 % 2 * (cw + 4), ly + 18 + n as i32 / 2 * 14);
            let item = Item::Member(m.id);
            if kicking && self.sel == item {
                cv.frame(cx - 2, cy - 2, cw + 2, 14, 1, [224, 24, 16]);
            }
            hits.push(([cx - 2, cy - 2, cw + 2, 14], item));
            let ms = if m.ms >= 0 { format!("{}MS", m.ms) } else { String::new() };
            cv.small_right(a, cx + cw - 4, cy + 1, &ms, DIM);
            let host = if m.id == r.host { "* " } else { "" };
            let state = if m.sit { " (OUT)" } else { "" };
            let name = a.cut(Font::Small, &format!("{host}{}{state}", m.name), cw - 14 - a.width(Font::Small, &ms));
            let c = match () {
                _ if m.id == r.me => GOLD,
                _ if m.sit => DIM,
                _ => WHITE,
            };
            cv.small(a, cx, cy + 1, &name, c);
        }
        let mine = r.mine().map_or((false, false, false), |m| (m.ready, m.sit, r.fight && r.up.contains(&m.id)));
        self.room = Some(r);
        if kicking {
            self.hits.extend(hits);
        }
        // Buttons, under the chat.
        let items: Vec<Item> = if kicking { vec![Item::Back] } else { self.items() };
        // (Two to a row where they go together.)
        let second = |i: &Item| matches!(i, Item::Chat | Item::Kick);
        let first = |i: &Item| matches!(i, Item::Sit | Item::Settings);
        let pitch = 17;
        let bh = items.iter().filter(|i| !second(i)).count() as i32 * pitch + 11;
        let by = H - 16 - bh;
        self.draw_chat(a, cv, [x2, 41, w2, by - 4 - 41], "ROOM CHAT", true);
        cv.window(a, x2, by, w2, bh, "");
        let mut row = -1;
        for item in items {
            let half = (w2 - 20) / 2;
            let (dx, bw) = if second(&item) { (half + 4, half) } else { (0, if first(&item) { half } else { w2 - 16 }) };
            row += !second(&item) as i32;
            let label = match item {
                Item::Ready if mine.2 => "YOU ARE FIGHTING",
                Item::Ready if mine.0 => "NOT READY",
                Item::Ready => "READY",
                Item::Sit if mine.1 => "GET IN LINE",
                Item::Sit => "SIT OUT",
                Item::Team => "SWITCH TEAM",
                Item::Watch => "WATCH THE FIGHT",
                Item::Chat => "CHAT",
                Item::Invite => "COPY INVITE LINK",
                Item::Settings => "SETTINGS",
                Item::Kick => "KICK",
                Item::Leave => "LEAVE ROOM",
                _ => "BACK",
            };
            self.button(a, cv, [x2 + 8 + dx, by + 6 + row * pitch, bw, 15], item, label);
        }
    }

    fn draw_chat(&mut self, a: &Art, cv: &mut Canvas, r: [i32; 4], title: &str, room: bool) {
        let [x, y, w, h] = r;
        cv.window(a, x, y, w, h, title);
        let typing = self.typing.as_ref().filter(|t| t.what == What::Chat);
        let (left, inner) = (x + 9, w - 18);
        let mut lines: Vec<(String, usize, Rgb, Rgb)> = vec![];
        for (who, text) in if room { &self.chat } else { &self.main } {
            let all = if who.is_empty() { text.clone() } else { format!("{who}: {text}") };
            let c = if who.is_empty() { GOLD } else { WHITE };
            for (n, l) in a.wrap(Font::Small, &all, inner).into_iter().enumerate() {
                let named = if n == 0 && !who.is_empty() { (who.len() + 1).min(l.len()) } else { 0 };
                lines.push((l, named, Self::tint(who), c));
            }
        }
        let typed: Vec<String> = typing.map_or(vec![], |t| {
            let mark = if self.now / 300.0 % 2.0 < 1.0 { "_" } else { " " };
            a.wrap(Font::Small, &format!("> {}{mark}", t.text), inner)
        });
        let rows = ((h - 24) / 10).max(1) as usize;
        let room_for = rows.saturating_sub(typed.len());
        self.back = self.back.min(lines.len().saturating_sub(room_for));
        let end = lines.len() - self.back;
        let from = end.saturating_sub(room_for);
        for (n, (l, named, tint, c)) in lines[from..end].iter().enumerate() {
            let ly = y + 20 + n as i32 * 10;
            // (Lines are ASCII: the name's bytes are its letters.)
            cv.small(a, left, ly, &l[..*named], *tint);
            cv.small(a, left + a.width(Font::Small, &l[..*named]), ly, &l[*named..], *c);
        }
        if self.back > 0 {
            cv.small_right(a, x + w - 9, y + 5, "NEWER BELOW", GOLD);
        }
        for (n, l) in typed.iter().enumerate() {
            let ly = y + 20 + (room_for.max(rows - typed.len().min(rows)) + n) as i32 * 10;
            cv.small(a, left, ly, l, GREEN);
        }
        if lines.is_empty() && typed.is_empty() {
            cv.small_mid(a, x, w, y + h / 2, "PRESS T TO TALK", DIM);
        }
    }

    /// A name's own colour.
    fn tint(name: &str) -> Rgb {
        const TINTS: [Rgb; 8] = [[255, 136, 120], [120, 200, 255], [160, 240, 136], [255, 176, 88], [216, 152, 255], [96, 232, 208], [255, 152, 208], [200, 208, 120]];
        let h = name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b.to_ascii_lowercase() as u32).wrapping_mul(0x0100_0193));
        TINTS[(h >> 13) as usize % TINTS.len()]
    }

    /// What is typed that has no place on the page.
    fn draw_typing(&mut self, a: &Art, cv: &mut Canvas) {
        let Some(t) = &self.typing else { return };
        let title = match t.what {
            What::Code => "THE ROOM'S CODE",
            What::Key(_) => "ITS PASSWORD",
            _ => return,
        };
        let (w, h) = (220, 70);
        let (x, y) = ((cv.w - w) / 2, (H - h) / 2);
        cv.window(a, x, y, w, h, title);
        cv.card(a, x + 14, y + 25, w - 28, 30, true);
        let text = format!("{}{}", t.text, if self.now / 300.0 % 2.0 < 1.0 { "_" } else { " " });
        cv.text_mid(a, Font::Big, x, w, y + 32, &text, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lobby() -> Lobby {
        let mut l = Lobby::new(533);
        l.open("liu kang", 13, "");
        l.connected(true);
        l.message(r#"{"t":"hi","id":1,"name":"LIU KANG"}"#);
        l.out.clear();
        l
    }

    fn room(host: i32, fight: bool) -> String {
        format!(r#"{{"t":"room","code":"ABCD","name":"X","mode":0,"max":4,"listed":true,"pass":"","host":{host},"me":1,"fight":{fight},"count":-1,"up":[1,2],"line":[{{"id":1,"name":"LIU KANG","face":13,"ready":false,"sit":false,"ms":20,"wins":0}},{{"id":2,"name":"KANO","face":99,"ready":true,"sit":false,"ms":-1,"wins":1}}]}}"#)
    }

    #[test]
    fn name_first() {
        let mut l = Lobby::new(400);
        l.open("", 0, "ABCD");
        assert_eq!(l.page, Page::Name);
        l.connected(true);
        assert!(l.out.is_empty());
        for k in ["k", "a", "n", "o"] {
            l.key("Key", k);
        }
        l.key("Enter", "Enter");
        l.key("Enter", "Enter");
        assert_eq!(l.name, "KANO");
        assert!(l.out[0].contains("\"do\":\"name\"") && l.out[1].contains("\"do\":\"hi\""));
        l.message(r#"{"t":"hi","id":1,"name":"KANO"}"#);
        assert!(l.out[2].contains("\"join\"") && l.out[2].contains("ABCD"));
    }

    #[test]
    fn a_room_and_back() {
        let mut l = lobby();
        l.key("Enter", "Enter");
        assert_eq!(l.out, ["{\"t\":\"quick\"}"]);
        l.message(&room(2, false));
        assert_eq!((l.page, l.sel.clone()), (Page::Room, Item::Ready));
        assert!(!l.items().contains(&Item::Kick));
        l.press(Press::Go);
        assert_eq!(l.out[1], "{\"t\":\"ready\",\"on\":true}");
        // The host's pages, and no longer the host on one.
        l.message(&room(1, true));
        assert!(l.items().contains(&Item::Kick) && l.items().contains(&Item::Watch));
        l.sel = Item::Kick;
        l.press(Press::Go);
        assert_eq!(l.page, Page::Kick);
        l.message(&room(2, false));
        assert_eq!(l.page, Page::Room);
        l.press(Press::Back);
        assert_eq!((l.page, l.out.last().unwrap().as_str()), (Page::Rooms, "{\"t\":\"leave\"}"));
        l.press(Press::Back);
        assert!(!l.open);
    }

    #[test]
    fn every_way_about_stays_on_something() {
        let mut l = lobby();
        l.message(r#"{"t":"lobby","online":2,"players":[],"rooms":[{"code":"AAAA","name":"A","ok":true},{"code":"BBBB","name":"B","ok":true}]}"#);
        for p in [Press::Up, Press::Down, Press::Left, Press::Right] {
            for _ in 0..12 {
                l.press(p);
                assert!(l.items().contains(&l.sel));
            }
        }
        l.sel = Item::Card("BBBB".into());
        l.message(r#"{"t":"lobby","online":2,"players":[],"rooms":[]}"#);
        l.press(Press::Down);
        assert!(l.items().contains(&l.sel));
    }

    #[test]
    fn chat_is_typed() {
        let mut l = lobby();
        l.key("KeyT", "t");
        for k in ["h", "i", "\""] {
            l.key("", k);
        }
        l.key("Enter", "Enter");
        assert_eq!(l.out, [r#"{"t":"chat","text":"hi\""}"#]);
    }
}
