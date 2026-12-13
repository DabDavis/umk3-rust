//! Online play: two machines, far apart, kept the same by running the same
//! inputs (rollback). Nothing here knows the network: the host carries
//! [`Session::packet`]s to the other side, however it likes, lost and out
//! of order as may be (each says all that is not yet acknowledged).
//!
//! Each side runs its whole game. A player's buttons count `delay` frames
//! after they are read, and are sent at once; a frame whose other player's
//! buttons are not here yet runs on a guess (they hold what they held),
//! and when the guess proves wrong the game goes back to that frame
//! ([`Machine::restore`]) and runs to the present again, unseen and
//! unheard. That needs a screen drawn whole every frame (fights, the
//! fighter select); on any other both sides wait for each other, with a
//! delay long enough that they seldom have to.

use std::collections::VecDeque;
use umk3_port::native::dcs::Dcs;
use umk3_port::native::machine::{Machine, Saved, Stop, FRAME_SECONDS};

use crate::input;

/// The protocol's version: both sides must have the same.
pub const VERSION: u32 = 5;

/// What two players' games must have the same: the protocol, the game's
/// code and its ROM (a custom level is in it).
pub fn id(rom: &[u16]) -> String {
    let h = rom.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &w| (h ^ w as u64).wrapping_mul(0x100_0000_01b3));
    format!("{VERSION}-{}-{h:016x}", umk3_port::GAME)
}

/// Frames from a button's press to its effect, at least and most.
const DELAY: i64 = 2;
const DELAY_MAX: i64 = 14;
/// Frames run on guesses, at most.
const MAX_AHEAD: i64 = 8;
/// Frames of way there (one way) covered by guessing before the delay grows.
const GUESS: f64 = 5.0;
const RING: usize = 256;
const SNAPS: usize = MAX_AHEAD as usize + 4;
/// Frames between checksums.
const HASH_EVERY: i64 = 64;
/// What a player's buttons may be: no coins.
const BUTTONS: u16 = 0x3ff | input::START;

// ------------------------------------------------------------ the start

/// Brings a fresh machine (blank CMOS) to the mode select, where the
/// players choose their match, the same way on both sides.
pub struct Boot {
    seed: u32,
    players: usize,
    /// The places with a player (in teams, one may be alone).
    here: Vec<bool>,
    n: u32,
    /// The sound commands since the attract mode was left.
    heard: Vec<u16>,
}

const COIN_FROM: u32 = 120;
const BOOT_MAX: u32 = 20_000;
/// Memory accesses one frame may take (a wait that never ends otherwise).
const FRAME_MAX: u64 = 100_000_000;

impl Boot {
    /// `mode`: the lobby's choice of match (0 one on one, 1 two on two,
    /// 2 two on two with a player for each fighter).
    pub fn new(m: &mut Machine, seed: u32, mode: u32) -> Boot {
        let b = &mut m.board;
        b.mute = true;
        b.menu.versus = true;
        (b.menu.mode, b.menu.set) = ((mode > 0) as u32, true);
        // The boot check's "any button to continue" waits inside one frame.
        let mut inner = 0u32;
        b.on_inner_frame = Some(Box::new(move |b| {
            inner += 1;
            b.ports[0] = if inner > 60 && inner / 8 % 2 == 1 { !input::HP } else { 0xffff };
            inner < 20_000
        }));
        let players = if mode == 2 { 4 } else { 2 };
        Boot { seed, players, here: vec![true; players], n: 0, heard: Vec::new() }
    }

    /// Which places have a player: one alone in a team plays both its
    /// fighters (the empty place's buttons are its mate's).
    pub fn seats(&mut self, here: &[bool]) {
        for (h, &on) in self.here.iter_mut().zip(here) {
            *h = on;
        }
    }

    /// A frame of it: the session, once there.
    pub fn step(&mut self, m: &mut Machine, me: usize) -> Result<Option<Session>, String> {
        let coin = self.n >= COIN_FROM && m.board.game_state() == 1 && self.n / 8 % 4 == 0;
        m.board.ports = [0xffff, 0xffff, m.board.ports[2], if coin { !1 } else { 0xffff }];
        m.run_frame().map_err(|s| format!("{s:?}"))?;
        self.n += 1;
        let cmds = std::mem::take(&mut m.board.sound.commands);
        m.board.sound.log.clear();
        match m.board.game_state() {
            0x14 => self.heard.extend(cmds),
            _ => self.heard.clear(),
        }
        if m.board.game_state() != 0x14 {
            return if self.n > BOOT_MAX { Err("the mode select did not come".into()) } else { Ok(None) };
        }
        let b = &mut m.board;
        b.mute = false;
        b.on_inner_frame = Some(Box::new(|b| b.frame_accesses < FRAME_MAX));
        b.stir(self.seed as u64);
        let mut s = Session::new(me, self.players);
        s.seats(&self.here);
        s.to_play = std::mem::take(&mut self.heard);
        Ok(Some(s))
    }
}

// ---------------------------------------------------------- the session

pub enum Step {
    /// A frame went by.
    Ran,
    /// None: the other side is to catch up.
    Waited,
    /// The match is over, for good: the side that won (-1: neither). The
    /// packets go on a little, for the other side to get here too.
    Over(i32),
}

/// How it goes, for the host to show.
#[derive(Default, Clone, Copy, Debug)]
pub struct Stats {
    pub frame: i64,
    /// To the other side and back (ms).
    pub ping: f64,
    pub delay: i64,
    pub rollbacks: u64,
    /// Frames run again.
    pub again: u64,
    pub again_max: i64,
    pub waited: u64,
    /// Checksums that were the same.
    pub agreed: u64,
}

/// Another player, as far as their packets say.
#[derive(Clone)]
struct Other {
    /// The last of our buttons they have.
    acked: i64,
    /// Their frame, and when they said so (ms).
    remote: (i64, f64),
    /// How far ahead of them we seem, how far ahead of us they say they seem.
    lead: (f64, f64),
    heard: bool,
    theirs: Option<(i64, u64)>,
    compared: i64,
}

/// Which of a side's two players has its controls, in two on two: while
/// the fighters are picked, the first until theirs is; then the one whose
/// fighter is in (the first's begins round 1 and 3, the second's round 2).
fn driver(m: &Machine, side: usize) -> usize {
    const PROCESSES: u32 = 0x0106_A0A0;
    const ROUND: u32 = 0x0106_2290;
    const FIGHTER: [u32; 2] = [0x0106_0A10, 0x0106_15C0];
    let b = &m.board;
    let w = |a: u32| b.ram[(a.wrapping_sub(0x0100_0000) >> 4) as usize % b.ram.len()];
    let l = |a: u32| w(a) as u32 | (w(a + 0x10) as u32) << 16;
    let there = |p: u32| (0x0100_0000..0x0140_0000).contains(&p);
    match b.game_state() {
        // (The first picker's process.)
        4 => {
            let mut p = l(PROCESSES);
            for _ in 0..200 {
                if !there(p) {
                    break;
                }
                if w(p + 0x20) == [0xB, 0xD][side] {
                    return 0;
                }
                p = l(p);
            }
            1
        }
        2 | 5..=7 => {
            let p = l(FIGHTER[side]);
            let partner = there(p) && w(p + 0x210) & 0x100 != 0;
            (partner != (w(ROUND) == 2)) as usize
        }
        _ => 0,
    }
}

pub struct Session {
    me: usize,
    /// The players: two, or four; the even are side 0's.
    n: usize,
    /// Whose buttons each place has: its own, or (no one there) its mate's.
    stand: Vec<usize>,
    /// The next frame to run.
    frame: i64,
    /// Each player's buttons, by frame, and the last frame they are known for.
    inputs: Vec<Vec<u16>>,
    conf: Vec<i64>,
    /// Both sides' as the frames were run with them.
    used: Vec<[u16; 2]>,
    /// Whose (the player's) they were.
    whose: Vec<[usize; 2]>,
    /// The earliest frame run on a wrong guess.
    roll_to: Option<i64>,
    snaps: Vec<(i64, Saved)>,
    /// By player; our own is not looked at.
    others: Vec<Other>,
    delay: i64,
    was_whole: bool,
    /// Waits for the other side's buttons since the delay was last set,
    /// and the delay's growth for them.
    short: u32,
    set_at: i64,
    grown: i64,
    /// The frame at which we last waited for the clocks' sake.
    eased: i64,
    hashes: VecDeque<(i64, u64)>,
    hash_next: i64,
    /// The two sides' games differ (from this frame's checksum).
    pub desync: Option<i64>,
    pub stats: Stats,
    // Sound: the board's program, kept out of the machine (it is not put
    // back), and what it has been given.
    pub dcs: Option<Box<Dcs>>,
    owed: f64,
    to_play: Vec<u16>,
    played: VecDeque<(i64, u16)>,
    orphans: Vec<(i64, u16)>,
    /// The frames whose buttons have gone on the tape ([`Session::tape`]).
    taped: i64,
}

impl Session {
    /// Player `me` of `n` (2 or 4).
    pub fn new(me: usize, n: usize) -> Session {
        let other = Other { acked: DELAY - 1, remote: (0, 0.0), lead: (0.0, 0.0), heard: false, theirs: None, compared: 0 };
        Session {
            me,
            n,
            stand: (0..n).collect(),
            frame: 0,
            inputs: vec![vec![0; RING]; n],
            conf: vec![DELAY - 1; n],
            used: vec![[0; 2]; RING],
            whose: vec![[0, 1]; RING],
            roll_to: None,
            snaps: (0..SNAPS).map(|_| (-1, Saved::default())).collect(),
            others: vec![other; n],
            delay: DELAY,
            was_whole: false,
            short: 0,
            set_at: 0,
            grown: 0,
            eased: 0,
            hashes: VecDeque::new(),
            hash_next: HASH_EVERY,
            desync: None,
            stats: Stats::default(),
            dcs: None,
            owed: 0.0,
            to_play: Vec::new(),
            played: VecDeque::new(),
            orphans: Vec::new(),
            taped: 0,
        }
    }

    /// Which places have a player (see [`Boot::seats`]); a place and its
    /// mate are never both empty.
    pub fn seats(&mut self, here: &[bool]) {
        for (i, s) in self.stand.iter_mut().enumerate() {
            let away = here.get(i) == Some(&false) && here.get(i ^ 2) != Some(&false) && i ^ 2 < self.n;
            *s = if away { i ^ 2 } else { i };
        }
    }

    /// The players there are, but this one.
    fn present(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.n).filter(|&i| i != self.me && self.stand[i] == i)
    }

    /// The last frame all players' buttons are known for.
    fn all_known(&self) -> i64 {
        (0..self.n).filter(|&i| self.stand[i] == i).map(|i| self.conf[i]).min().unwrap_or(0)
    }

    fn heard(&self) -> impl Iterator<Item = &Other> {
        self.others.iter().enumerate().filter(|(i, o)| *i != self.me && o.heard).map(|(_, o)| o)
    }

    /// The last frame all the others' buttons are known for.
    fn known(&self) -> i64 {
        self.present().map(|i| self.conf[i]).min().unwrap_or(0)
    }

    /// Frames it takes to the others, one way, to the farthest (both
    /// sides' leads are too great by it).
    fn one_way(&self) -> f64 {
        // (A step looks before it runs its frame, a packet speaks after.)
        self.heard().map(|o| (o.lead.0 + o.lead.1) / 2.0 + 0.8).fold(0.0, f64::max).clamp(0.0, 60.0)
    }

    /// Whether the frame last run had this player's buttons (a team's two
    /// take turns).
    pub fn driving(&self) -> bool {
        self.whose[(self.frame - 1).max(0) as usize % RING].contains(&self.me)
    }

    /// Runs the next frame if it can be: `now` in ms, `read` reads the
    /// player's buttons (input.rs's bits).
    pub fn step(&mut self, m: &mut Machine, now: f64, read: &mut dyn FnMut() -> u16) -> Result<Step, Stop> {
        self.roll_back(m)?;
        self.settle();
        // (Not while it may yet be taken back: it ended on a guess.)
        if let Some(won) = m.board.menu.over.filter(|_| self.known() >= self.frame - 1) {
            return Ok(Step::Over(won));
        }
        let whole = m.board.whole();
        let heard_any = self.heard().next().is_some();
        if heard_any {
            let frame = self.frame as f64;
            for o in self.others.iter_mut().filter(|o| o.heard) {
                let there = o.remote.0 as f64 + (now - o.remote.1) / 1000.0 / FRAME_SECONDS;
                o.lead.0 += (frame - there - o.lead.0) * 0.1;
            }
            self.stats.ping = self.one_way() * 2.0 * FRAME_SECONDS * 1000.0;
            if whole != self.was_whole || (self.frame % 128 == 0 && self.frame != self.set_at) {
                if whole && self.was_whole {
                    self.grown = (self.grown + if self.short > 5 { 1 } else if self.short == 0 { -1 } else { 0 }).clamp(0, 8);
                }
                (self.short, self.set_at) = (0, self.frame);
                let w = self.one_way();
                self.delay = if whole { (w - GUESS).ceil().max(0.0) as i64 + self.grown.max(0) } else { w.ceil() as i64 + 1 }.clamp(DELAY, DELAY_MAX);
            }
        }
        self.was_whole = whole;
        self.stats.delay = self.delay;
        // Our buttons, for the frame they will count in.
        while self.conf[self.me] < self.frame + self.delay {
            let f = self.conf[self.me] + 1;
            self.inputs[self.me][f as usize % RING] = read() & BUTTONS;
            self.conf[self.me] = f;
        }
        let ahead = self.frame - self.known();
        // A guess only where it can be taken back; and the side that is
        // ahead lets the other catch up, a frame at a time.
        let ease = self.heard().any(|o| (o.lead.0 - o.lead.1) / 2.0 > 1.0) && self.frame - self.eased > 12;
        if ahead > if whole { MAX_AHEAD } else { 0 } || ease {
            if ease {
                self.eased = self.frame;
            } else {
                self.short += 1;
            }
            self.stats.waited += 1;
            return Ok(Step::Waited);
        }
        if ahead > 0 || self.frame % HASH_EVERY == 0 {
            self.save(m);
        }
        self.run(m, false)?;
        self.stats.frame = self.frame;
        self.sound(m);
        Ok(Step::Ran)
    }

    fn save(&mut self, m: &Machine) {
        let s = &mut self.snaps[self.frame as usize % SNAPS];
        s.0 = self.frame;
        m.save(&mut s.1);
    }

    /// Runs frame `self.frame`, `again` or for the first time.
    fn run(&mut self, m: &mut Machine, again: bool) -> Result<(), Stop> {
        let f = self.frame;
        let at = |f: i64| f as usize % RING;
        let mut bits = [0; 2];
        for (side, b) in bits.iter_mut().enumerate() {
            let who = self.stand[side + if self.n > 2 { 2 * driver(m, side) } else { 0 }];
            // (The guess: the last there is, held.)
            *b = self.inputs[who][at(f.min(self.conf[who]))];
            self.whose[at(f)][side] = who;
        }
        self.used[at(f)] = bits;
        let p = input::ports(bits[0], bits[1], false, false);
        (m.board.ports[0], m.board.ports[1], m.board.ports[3]) = (p[0], p[1], p[2]);
        m.board.mute = again;
        let r = m.run_frame();
        m.board.mute = false;
        r?;
        m.board.sound.log.clear();
        for c in std::mem::take(&mut m.board.sound.commands) {
            // (Played already, when this frame was run before.)
            match self.orphans.iter().position(|o| o.1 == c) {
                Some(i) => drop(self.orphans.remove(i)),
                None => self.to_play.push(c),
            }
            self.played.push_back((f, c));
        }
        self.frame += 1;
        Ok(())
    }

    /// Back to the first frame run on a wrong guess, and on to the present.
    fn roll_back(&mut self, m: &mut Machine) -> Result<(), Stop> {
        let Some(to) = self.roll_to.take().filter(|&t| t < self.frame) else { return Ok(()) };
        let now = self.frame;
        let s = &self.snaps[to as usize % SNAPS];
        assert!(s.0 == to, "rolled back past what is kept");
        m.restore(&s.1);
        while let Some(&(f, c)) = self.played.back().filter(|p| p.0 >= to) {
            self.orphans.insert(0, (f, c));
            self.played.pop_back();
        }
        self.frame = to;
        while self.frame < now {
            if self.frame > to && (self.frame > self.known() || self.frame % HASH_EVERY == 0) {
                self.save(m);
            }
            self.run(m, true)?;
        }
        self.stats.rollbacks += 1;
        self.stats.again += (now - to) as u64;
        self.stats.again_max = self.stats.again_max.max(now - to);
        Ok(())
    }

    /// Checksums of frames that will not be run again.
    fn settle(&mut self) {
        // (The state before frame n is settled once all before n is known.)
        while self.hash_next < self.frame && self.hash_next <= self.all_known() + 1 {
            let f = self.hash_next;
            self.hash_next += HASH_EVERY;
            let s = &self.snaps[f as usize % SNAPS];
            if s.0 == f {
                self.hashes.push_back((f, s.1.hash()));
                if self.hashes.len() > 16 {
                    self.hashes.pop_front();
                }
            }
        }
        for o in self.others.iter_mut() {
            let Some((f, h)) = o.theirs.filter(|t| t.0 > o.compared) else { continue };
            if let Some(&(_, mine)) = self.hashes.iter().find(|x| x.0 == f) {
                o.compared = f;
                if mine == h {
                    self.stats.agreed += 1;
                } else if self.desync.is_none() {
                    self.desync = Some(f);
                }
            }
        }
        let keep = self.frame - 60;
        while self.played.front().is_some_and(|p| p.0 < keep) {
            self.played.pop_front();
        }
        let keep = self.frame - 10;
        self.orphans.retain(|o| o.0 >= keep);
    }

    /// A frame's sound, into the machine's samples.
    fn sound(&mut self, m: &mut Machine) {
        let cmds = std::mem::take(&mut self.to_play);
        let Some(d) = self.dcs.as_mut() else { return };
        for c in cmds {
            d.write_latch((c >> 8) as u8);
            d.write_latch(c as u8);
        }
        self.owed += umk3_port::native::dcs::SAMPLE_RATE as f64 * FRAME_SECONDS;
        let n = self.owed as usize;
        self.owed -= n as f64;
        d.render(&mut m.board.sound.samples, n);
    }

    /// What those who watch are to be sent: both sides' buttons, for the
    /// frames they are known for and have not gone yet (`all`: however few).
    pub fn tape(&mut self, all: bool) -> Option<Vec<u8>> {
        // (Of frames run, and not to be run again: whose they are is known.)
        let known = (self.all_known() + 1).min(self.frame).min(self.roll_to.unwrap_or(i64::MAX));
        let n = (known - self.taped).min(200);
        if n < if all { 1 } else { 8 } {
            return None;
        }
        let mut p = vec![TAPE];
        p.extend((self.taped as u32).to_le_bytes());
        for f in self.taped..self.taped + n {
            for b in self.used[f as usize % RING] {
                p.extend(b.to_le_bytes());
            }
        }
        self.taped += n;
        Some(p)
    }

    /// The other player's buttons as the last frame was run with them.
    pub fn guessed(&self) -> u16 {
        self.used[(self.frame - 1) as usize % RING][1 - self.me % 2]
    }

    /// What to send the other side now (after each step).
    pub fn packet(&self) -> Vec<u8> {
        let last = self.conf[self.me];
        let acked = self.present().map(|i| self.others[i].acked).min().unwrap_or(0);
        let from = (acked + 1).max(last - 100);
        let mut p = vec![VERSION as u8, self.me as u8];
        p.extend((from as u32).to_le_bytes());
        p.extend((self.frame as u32).to_le_bytes());
        let (hf, h) = self.hashes.back().copied().unwrap_or_default();
        p.extend((hf as u32).to_le_bytes());
        p.extend(h.to_le_bytes());
        // To each player: what we have of theirs, and our lead.
        for (i, o) in self.others.iter().enumerate() {
            p.extend((self.conf[i] as u32).to_le_bytes());
            p.extend(((o.lead.0 * 16.0).clamp(-30000.0, 30000.0) as i16).to_le_bytes());
        }
        for f in from..=last {
            p.extend(self.inputs[self.me][f as usize % RING].to_le_bytes());
        }
        p
    }

    /// A packet from the other side (`now` in ms). Not trusted.
    pub fn receive(&mut self, p: &[u8], now: f64) {
        let head = 22 + 6 * self.n;
        if p.len() < head || p[0] != VERSION as u8 || (p.len() - head) % 2 != 0 {
            return;
        }
        let u32_at = |i: usize| u32::from_le_bytes(p[i..i + 4].try_into().unwrap()) as i64;
        let them = p[1] as usize;
        if them >= self.n || them == self.me || self.stand[them] != them {
            return;
        }
        let mine = 22 + 6 * self.me;
        let (from, frame, ack) = (u32_at(2), u32_at(6), u32_at(mine));
        let lead = i16::from_le_bytes([p[mine + 4], p[mine + 5]]) as f64 / 16.0;
        let hash = (u32_at(10), u64::from_le_bytes(p[14..22].try_into().unwrap()));
        let o = &mut self.others[them];
        if ack <= self.conf[self.me] {
            o.acked = o.acked.max(ack);
        }
        if !o.heard || frame > o.remote.0 {
            if !o.heard {
                o.lead.0 = (self.frame - frame) as f64;
            }
            o.remote = (frame, now);
            o.lead.1 = lead;
            o.heard = true;
        }
        if hash.0 > o.theirs.map_or(0, |t| t.0) {
            o.theirs = Some(hash);
        }
        for (i, w) in p[head..].chunks_exact(2).enumerate() {
            let f = from + i as i64;
            // (Known; or a gap, which the next packet fills; or too far on.)
            if f <= self.conf[them] {
                continue;
            }
            if f != self.conf[them] + 1 || f > self.frame + 100 {
                break;
            }
            let v = u16::from_le_bytes([w[0], w[1]]) & BUTTONS;
            self.inputs[them][f as usize % RING] = v;
            self.conf[them] = f;
            // (One of a team who had no say then was not guessed.)
            let (at, side) = (f as usize % RING, them % 2);
            if f < self.frame && self.whose[at][side] == them && self.used[at][side] != v {
                self.roll_to = Some(self.roll_to.map_or(f, |t| t.min(f)));
            }
        }
    }
}

// ------------------------------------------------------------- watching

/// A tape message's first byte; then its first frame, then both players'
/// buttons by frame.
pub const TAPE: u8 = b'W';
/// Frames kept in hand, so that the picture does not stop and go.
const IN_HAND: usize = 24;
/// Frames behind at which it is run faster, and still faster unseen.
const BEHIND: usize = 60;

/// Another two players' match, from its tape.
pub struct Watch {
    s: Session,
    tape: VecDeque<[u16; 2]>,
    /// The frames received so far.
    got: i64,
    /// Waiting for frames in hand.
    filling: bool,
    /// The tape has a hole in it.
    pub torn: bool,
}

impl Watch {
    pub fn new(mut s: Session) -> Watch {
        // (The tape has the two sides' buttons, whoever's they are.)
        s.n = 2;
        s.stand = vec![0, 1];
        Watch { s, tape: VecDeque::new(), got: 0, filling: true, torn: false }
    }

    pub fn dcs(&mut self) -> &mut Option<Box<Dcs>> {
        &mut self.s.dcs
    }

    pub fn frame(&self) -> i64 {
        self.s.frame
    }

    /// Frames received and not yet run.
    pub fn behind(&self) -> usize {
        self.tape.len()
    }

    /// A piece of the tape. Not trusted.
    pub fn receive(&mut self, p: &[u8]) {
        if p.len() < 5 || p[0] != TAPE || (p.len() - 5) % 4 != 0 {
            return;
        }
        let from = u32::from_le_bytes(p[1..5].try_into().unwrap()) as i64;
        if from > self.got {
            self.torn = true;
            return;
        }
        for (i, w) in p[5..].chunks_exact(4).enumerate() {
            if from + i as i64 == self.got {
                let at = |i: usize| u16::from_le_bytes([w[i], w[i + 1]]) & BUTTONS;
                self.tape.push_back([at(0), at(2)]);
                self.got += 1;
            }
        }
    }

    /// Runs the frames due (one; more when behind, as long as `more` says).
    pub fn step(&mut self, m: &mut Machine, mut more: impl FnMut() -> bool) -> Result<Step, Stop> {
        let mut ran = false;
        loop {
            if let Some(won) = m.board.menu.over {
                return Ok(Step::Over(won));
            }
            let behind = self.tape.len();
            // (What is left once the players have done comes without a wait.)
            self.filling &= behind < IN_HAND;
            let Some(b) = self.tape.front().copied().filter(|_| !self.filling) else {
                self.filling = true;
                break;
            };
            self.tape.pop_front();
            let s = &mut self.s;
            for n in 0..2 {
                s.inputs[n][s.frame as usize % RING] = b[n];
                s.conf[n] = s.frame;
            }
            // (Unseen only where the next picture is drawn whole.)
            let unseen = behind > BEHIND && m.board.whole();
            s.run(m, unseen)?;
            s.played.clear();
            ran = true;
            if behind > BEHIND {
                s.to_play.clear();
            } else {
                s.sound(m);
            }
            if behind <= BEHIND || !more() {
                break;
            }
        }
        Ok(if ran { Step::Ran } else { Step::Waited })
    }

    /// No more will come: what is here is run to its end.
    pub fn finish(&mut self) {
        self.filling = false;
    }
}
