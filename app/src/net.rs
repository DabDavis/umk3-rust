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
pub const VERSION: u32 = 3;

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
    n: u32,
    /// The sound commands since the attract mode was left.
    heard: Vec<u16>,
}

const COIN_FROM: u32 = 120;
const BOOT_MAX: u32 = 20_000;
/// Memory accesses one frame may take (a wait that never ends otherwise).
const FRAME_MAX: u64 = 100_000_000;

impl Boot {
    /// `mode`: the lobby's choice of match (0 one on one, 1 two on two).
    pub fn new(m: &mut Machine, seed: u32, mode: u32) -> Boot {
        let b = &mut m.board;
        b.mute = true;
        b.menu.versus = true;
        (b.menu.mode, b.menu.set) = (mode & 1, true);
        // The boot check's "any button to continue" waits inside one frame.
        let mut inner = 0u32;
        b.on_inner_frame = Some(Box::new(move |b| {
            inner += 1;
            b.ports[0] = if inner > 60 && inner / 8 % 2 == 1 { !input::HP } else { 0xffff };
            inner < 20_000
        }));
        Boot { seed, n: 0, heard: Vec::new() }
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
        let mut s = Session::new(me);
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

pub struct Session {
    me: usize,
    /// The next frame to run.
    frame: i64,
    /// Each player's buttons, by frame, and the last frame they are known for.
    inputs: [Vec<u16>; 2],
    conf: [i64; 2],
    /// The other player's as the frames were run with them.
    used: Vec<u16>,
    /// The earliest frame run on a wrong guess.
    roll_to: Option<i64>,
    snaps: Vec<(i64, Saved)>,
    /// The last of our frames the other side says it has.
    acked: i64,
    delay: i64,
    was_whole: bool,
    /// Waits for the other side's buttons since the delay was last set,
    /// and the delay's growth for them.
    short: u32,
    set_at: i64,
    grown: i64,
    /// The other side's frame, and when it said so (ms).
    remote: (i64, f64),
    /// How far ahead of it we seem, how far ahead of us it says it seems.
    lead: (f64, f64),
    heard_any: bool,
    /// The frame at which we last waited for the clocks' sake.
    eased: i64,
    hashes: VecDeque<(i64, u64)>,
    hash_next: i64,
    theirs: Option<(i64, u64)>,
    compared: i64,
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
    pub fn new(me: usize) -> Session {
        Session {
            me,
            frame: 0,
            inputs: [vec![0; RING], vec![0; RING]],
            conf: [DELAY - 1; 2],
            used: vec![0; RING],
            roll_to: None,
            snaps: (0..SNAPS).map(|_| (-1, Saved::default())).collect(),
            acked: DELAY - 1,
            delay: DELAY,
            was_whole: false,
            short: 0,
            set_at: 0,
            grown: 0,
            remote: (0, 0.0),
            lead: (0.0, 0.0),
            heard_any: false,
            eased: 0,
            hashes: VecDeque::new(),
            hash_next: HASH_EVERY,
            theirs: None,
            compared: 0,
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

    /// Frames it takes to the other side, one way (both sides' leads are
    /// too great by it).
    fn one_way(&self) -> f64 {
        // (A step looks before it runs its frame, a packet speaks after.)
        ((self.lead.0 + self.lead.1) / 2.0 + 0.8).clamp(0.0, 60.0)
    }

    /// Runs the next frame if it can be: `now` in ms, `read` reads the
    /// player's buttons (input.rs's bits).
    pub fn step(&mut self, m: &mut Machine, now: f64, read: &mut dyn FnMut() -> u16) -> Result<Step, Stop> {
        let them = 1 - self.me;
        self.roll_back(m)?;
        self.settle();
        // (Not while it may yet be taken back: it ended on a guess.)
        if let Some(won) = m.board.menu.over.filter(|_| self.conf[them] >= self.frame - 1) {
            return Ok(Step::Over(won));
        }
        let whole = m.board.whole();
        if self.heard_any {
            let there = self.remote.0 as f64 + (now - self.remote.1) / 1000.0 / FRAME_SECONDS;
            let lead = self.frame as f64 - there;
            self.lead.0 += (lead - self.lead.0) * 0.1;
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
        let ahead = self.frame - self.conf[them];
        // A guess only where it can be taken back; and the side that is
        // ahead lets the other catch up, a frame at a time.
        let ease = self.heard_any && (self.lead.0 - self.lead.1) / 2.0 > 1.0 && self.frame - self.eased > 12;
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
        let (f, them) = (self.frame, 1 - self.me);
        let at = |f: i64| f as usize % RING;
        // (The guess: the last there is, held.)
        let theirs = self.inputs[them][at(f.min(self.conf[them]))];
        self.used[at(f)] = theirs;
        let mut bits = [0; 2];
        bits[self.me] = self.inputs[self.me][at(f)];
        bits[them] = theirs;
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
            if self.frame > to && (self.frame > self.conf[1 - self.me] || self.frame % HASH_EVERY == 0) {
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
        while self.hash_next < self.frame && self.hash_next <= self.conf[0].min(self.conf[1]) + 1 {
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
        if let Some((f, h)) = self.theirs.filter(|t| t.0 > self.compared) {
            if let Some(&(_, mine)) = self.hashes.iter().find(|x| x.0 == f) {
                self.compared = f;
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

    /// What those who watch are to be sent: both players' buttons, for the
    /// frames they are known for and have not gone yet (`all`: however few).
    pub fn tape(&mut self, all: bool) -> Option<Vec<u8>> {
        let known = self.conf[0].min(self.conf[1]) + 1;
        let n = (known - self.taped).min(200);
        if n < if all { 1 } else { 8 } {
            return None;
        }
        let mut p = vec![TAPE];
        p.extend((self.taped as u32).to_le_bytes());
        for f in self.taped..self.taped + n {
            for i in &self.inputs {
                p.extend(i[f as usize % RING].to_le_bytes());
            }
        }
        self.taped += n;
        Some(p)
    }

    /// The other player's buttons as the last frame was run with them.
    pub fn guessed(&self) -> u16 {
        self.used[(self.frame - 1) as usize % RING]
    }

    /// What to send the other side now (after each step).
    pub fn packet(&self) -> Vec<u8> {
        let last = self.conf[self.me];
        let from = (self.acked + 1).max(last - 100);
        let mut p = vec![VERSION as u8];
        p.extend((from as u32).to_le_bytes());
        p.extend((self.conf[1 - self.me] as u32).to_le_bytes());
        p.extend((self.frame as u32).to_le_bytes());
        p.extend(((self.lead.0 * 16.0).clamp(-30000.0, 30000.0) as i16).to_le_bytes());
        let (hf, h) = self.hashes.back().copied().unwrap_or_default();
        p.extend((hf as u32).to_le_bytes());
        p.extend(h.to_le_bytes());
        for f in from..=last {
            p.extend(self.inputs[self.me][f as usize % RING].to_le_bytes());
        }
        p
    }

    /// A packet from the other side (`now` in ms). Not trusted.
    pub fn receive(&mut self, p: &[u8], now: f64) {
        const HEAD: usize = 27;
        if p.len() < HEAD || p[0] != VERSION as u8 || (p.len() - HEAD) % 2 != 0 {
            return;
        }
        let u32_at = |i: usize| u32::from_le_bytes(p[i..i + 4].try_into().unwrap()) as i64;
        let (from, ack, frame) = (u32_at(1), u32_at(5), u32_at(9));
        let lead = i16::from_le_bytes([p[13], p[14]]) as f64 / 16.0;
        let hash = (u32_at(15), u64::from_le_bytes(p[19..27].try_into().unwrap()));
        let them = 1 - self.me;
        if ack <= self.conf[self.me] {
            self.acked = self.acked.max(ack);
        }
        if !self.heard_any || frame > self.remote.0 {
            if !self.heard_any {
                self.lead.0 = (self.frame - frame) as f64;
            }
            self.remote = (frame, now);
            self.lead.1 = lead;
            self.heard_any = true;
        }
        if hash.0 > self.theirs.map_or(0, |t| t.0) {
            self.theirs = Some(hash);
        }
        for (i, w) in p[HEAD..].chunks_exact(2).enumerate() {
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
            if f < self.frame && self.used[f as usize % RING] != v {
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
    pub fn new(s: Session) -> Watch {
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
