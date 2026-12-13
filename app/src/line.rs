//! Online play's lines, for the window: the lobby server's (a WebSocket)
//! and, in a match, the one straight to the other player (a WebRTC data
//! channel, so browsers and windows can play each other), on a thread of
//! their own. The browser's are its own (web/page/net.js).

use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};
use tokio_tungstenite::tungstenite::Message;
use webrtc::api::APIBuilder;
use webrtc::data_channel::data_channel_init::RTCDataChannelInit;
use webrtc::data_channel::data_channel_message::DataChannelMessage;
use webrtc::data_channel::RTCDataChannel;
use webrtc::ice_transport::ice_candidate::RTCIceCandidateInit;
use webrtc::ice_transport::ice_server::RTCIceServer;
use webrtc::peer_connection::configuration::RTCConfiguration;
use webrtc::peer_connection::sdp::session_description::RTCSessionDescription;
use webrtc::peer_connection::RTCPeerConnection;

/// What came.
pub enum Event {
    /// The server is there; it no longer is (or could not be reached).
    Open,
    Closed,
    Text(String),
    /// The other player's packet, or a piece of a tape.
    Packet(Vec<u8>),
    /// The direct line broke.
    Cut,
}

enum Cmd {
    Connect(String),
    Close,
    Text(String),
    Binary(Vec<u8>),
    Packet(Vec<u8>),
    /// Direct lines, from this player to as many (each to one of a higher
    /// place is this side's to offer).
    /// Us, and the players to reach.
    Direct(usize, Vec<usize>),
    Signal(usize, Value),
    Hang,
}

/// The game's end of it.
pub struct Line {
    tx: UnboundedSender<Cmd>,
    rx: mpsc::Receiver<(u64, Event)>,
    /// The server connection and the match that count: what comes from
    /// older ones is dropped. (Even: the server's; odd: a match's.)
    server: u64,
    peer: u64,
    direct: Arc<AtomicBool>,
}

/// Messages waiting for the server past which a packet is not worth adding
/// (each packet says all that matters).
const QUEUED: usize = 16;
/// The same, in bytes, for the direct line.
const BUFFERED: usize = 8192;
const STUN: &str = "stun:stun.l.google.com:19302";

impl Line {
    pub fn new() -> Result<Line, String> {
        let (tx, cmds) = unbounded_channel();
        let (events, rx) = mpsc::channel();
        let direct = Arc::new(AtomicBool::new(false));
        let d = direct.clone();
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
        // (The first to ask for TLS decides whose: WebRTC's crates have ring too.)
        let _ = rustls::crypto::ring::default_provider().install_default();
        std::thread::Builder::new().name("net".into()).spawn(move || rt.block_on(run(cmds, events, d))).map_err(|e| e.to_string())?;
        Ok(Line { tx, rx, server: 0, peer: 1, direct })
    }

    pub fn event(&mut self) -> Option<Event> {
        loop {
            let (of, e) = self.rx.try_recv().ok()?;
            if of == self.server || of == self.peer {
                return Some(e);
            }
        }
    }

    fn send(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }

    pub fn connect(&mut self, url: &str) {
        self.server += 2;
        self.send(Cmd::Connect(url.into()));
    }

    pub fn close(&mut self) {
        self.server += 2;
        self.send(Cmd::Close);
    }

    pub fn text(&self, t: impl Into<String>) {
        self.send(Cmd::Text(t.into()));
    }

    /// To the server, none lost.
    pub fn binary(&self, p: Vec<u8>) {
        self.send(Cmd::Binary(p));
    }

    /// To the other player, by whichever line there is.
    pub fn packet(&self, p: Vec<u8>) {
        self.send(Cmd::Packet(p));
    }

    /// As player `me` of `n`.
    /// Direct lines to the players at `to` (we are `me`).
    pub fn direct(&mut self, me: usize, to: Vec<usize>) {
        self.hang();
        self.send(Cmd::Direct(me, to));
    }

    pub fn signal(&self, from: usize, d: Value) {
        self.send(Cmd::Signal(from, d));
    }

    /// The direct line is done with.
    pub fn hang(&mut self) {
        self.peer += 2;
        self.send(Cmd::Hang);
        self.direct.store(false, Ordering::Relaxed);
    }

    pub fn is_direct(&self) -> bool {
        self.direct.load(Ordering::Relaxed)
    }
}

/// The match the direct lines are for, the lines there are, by player, and
/// how many are wanted.
#[derive(Default)]
struct Lines {
    of: u64,
    open: HashMap<usize, Arc<RTCDataChannel>>,
    wanted: usize,
}
type Channel = Arc<Mutex<Lines>>;
type Events = mpsc::Sender<(u64, Event)>;

/// What goes out to the server, and how much of it waits.
#[derive(Clone)]
struct Out {
    tx: UnboundedSender<Message>,
    waiting: Arc<AtomicUsize>,
}

impl Out {
    fn send(&self, m: Message) {
        self.waiting.fetch_add(1, Ordering::Relaxed);
        let _ = self.tx.send(m);
    }
}

async fn run(mut cmds: UnboundedReceiver<Cmd>, events: Events, direct: Arc<AtomicBool>) {
    let (mut server, mut match_) = (0, 1);
    let mut out: Option<Out> = None;
    let mut peers: HashMap<usize, UnboundedSender<Value>> = HashMap::new();
    let channel: Channel = Default::default();
    while let Some(c) = cmds.recv().await {
        match c {
            Cmd::Connect(url) => {
                server += 2;
                let (tx, rx) = unbounded_channel();
                let o = Out { tx, waiting: Default::default() };
                out = Some(o.clone());
                tokio::spawn(serve(url, rx, o.waiting, server, events.clone()));
            }
            // (Its task ends with its sender.)
            Cmd::Close => {
                server += 2;
                out = None;
            }
            Cmd::Text(t) => drop(out.as_ref().map(|o| o.send(Message::text(t)))),
            Cmd::Binary(p) => drop(out.as_ref().map(|o| o.send(Message::binary(p)))),
            Cmd::Packet(p) => {
                let (to, all): (Vec<_>, bool) = {
                    let l = channel.lock().unwrap();
                    (l.open.values().cloned().collect(), l.all())
                };
                let p = Bytes::from(p);
                for d in to {
                    if d.buffered_amount().await < BUFFERED {
                        let _ = d.send(&p).await;
                    }
                }
                // (Somebody cannot be reached so: to all of them.)
                if let Some(o) = out.as_ref().filter(|o| !all && o.waiting.load(Ordering::Relaxed) < QUEUED) {
                    o.send(Message::binary(p));
                }
            }
            Cmd::Direct(me, all) => {
                *channel.lock().unwrap() = Lines { of: match_, open: HashMap::new(), wanted: all.len() };
                for to in all {
                let Some(o) = out.clone() else { continue };
                let (tx, rx) = unbounded_channel();
                peers.insert(to, tx);
                let offer = me < to;
                let p = Peer { to, out: o, events: events.clone(), of: match_, channel: channel.clone(), direct: direct.clone() };
                tokio::spawn(async move {
                    if let Err(e) = p.run(offer, rx).await {
                        eprintln!("direct connection: {e}");
                    }
                });
                }
            }
            Cmd::Signal(from, d) => drop(peers.get(&from).map(|p| p.send(d))),
            Cmd::Hang => {
                match_ += 2;
                peers.clear();
                *channel.lock().unwrap() = Lines { of: match_, ..Default::default() };
            }
        }
    }
}

/// The server's line, for as long as it holds and is wanted.
async fn serve(url: String, mut rx: UnboundedReceiver<Message>, waiting: Arc<AtomicUsize>, of: u64, events: Events) {
    let tell = |e: Event| drop(events.send((of, e)));
    let there = tokio::time::timeout(Duration::from_secs(10), tokio_tungstenite::connect_async_tls_with_config(url, None, true, None));
    let ws = match there.await {
        Ok(Ok((ws, _))) => ws,
        r => {
            match r {
                Ok(Err(e)) => eprintln!("online: {e}"),
                _ => eprintln!("online: no answer"),
            }
            return tell(Event::Closed);
        }
    };
    tell(Event::Open);
    let (mut to, mut from) = ws.split();
    loop {
        tokio::select! {
            m = rx.recv() => {
                let Some(m) = m else {
                    let _ = to.close().await;
                    return;
                };
                waiting.fetch_sub(1, Ordering::Relaxed);
                if to.send(m).await.is_err() {
                    break;
                }
            }
            m = from.next() => match m {
                Some(Ok(Message::Text(t))) => tell(Event::Text(t.as_str().into())),
                Some(Ok(Message::Binary(b))) => tell(Event::Packet(b.to_vec())),
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                // (Pings are answered by the library.)
                Some(Ok(_)) => {}
            }
        }
    }
    tell(Event::Closed);
}

impl Lines {
    fn all(&self) -> bool {
        self.wanted > 0 && self.open.len() == self.wanted
    }
}

/// Another player, directly.
struct Peer {
    to: usize,
    out: Out,
    events: Events,
    of: u64,
    channel: Channel,
    direct: Arc<AtomicBool>,
}

fn sig(out: &Out, to: usize, d: Value) {
    out.send(Message::text(json!({ "t": "sig", "to": to, "d": d }).to_string()));
}

impl Peer {
    /// Until the match hangs up (the signals end).
    async fn run(self, offer: bool, mut signals: UnboundedReceiver<Value>) -> Result<(), webrtc::Error> {
        let config = RTCConfiguration { ice_servers: vec![RTCIceServer { urls: vec![STUN.into()], ..Default::default() }], ..Default::default() };
        let pc = Arc::new(APIBuilder::new().build().new_peer_connection(config).await?);
        let r = self.talk(&pc, offer, &mut signals).await;
        // (What did not work out leaves the match on the server's line.)
        if r.is_err() {
            while signals.recv().await.is_some() {}
        }
        let _ = pc.close().await;
        r
    }

    async fn talk(&self, pc: &Arc<RTCPeerConnection>, offer: bool, signals: &mut UnboundedReceiver<Value>) -> Result<(), webrtc::Error> {
        let (out, to) = (self.out.clone(), self.to);
        pc.on_ice_candidate(Box::new(move |c| {
            if let Some(Ok(c)) = c.map(|c| c.to_json()) {
                sig(&out, to, json!({ "ice": c }));
            }
            Box::pin(async {})
        }));
        if offer {
            // (Late is lost: each packet says all that matters.)
            let how = RTCDataChannelInit { ordered: Some(false), max_retransmits: Some(0), ..Default::default() };
            self.hear(pc.create_data_channel("umk3", Some(how)).await?);
            let o = pc.create_offer(None).await?;
            pc.set_local_description(o.clone()).await?;
            sig(&self.out, self.to, json!({ "sdp": o }));
        } else {
            let me = self.parts();
            pc.on_data_channel(Box::new(move |d| {
                me.hear(d);
                Box::pin(async {})
            }));
        }
        // Candidates that came before the description they are for.
        let (mut early, mut told) = (vec![], false);
        while let Some(d) = signals.recv().await {
            if let Some(Ok(s)) = d.get("sdp").map(|s| serde_json::from_value::<RTCSessionDescription>(s.clone())) {
                pc.set_remote_description(s).await?;
                told = true;
                for c in early.drain(..) {
                    let _ = pc.add_ice_candidate(c).await;
                }
                if !offer {
                    let a = pc.create_answer(None).await?;
                    pc.set_local_description(a.clone()).await?;
                    sig(&self.out, self.to, json!({ "sdp": a }));
                }
            } else if let Some(Ok(c)) = d.get("ice").map(|c| serde_json::from_value::<RTCIceCandidateInit>(c.clone())) {
                if !told {
                    early.push(c);
                } else if let Err(e) = pc.add_ice_candidate(c).await {
                    // (A browser's own address may be a name only its network knows.)
                    let _ = e;
                }
            }
        }
        Ok(())
    }

    fn parts(&self) -> Peer {
        Peer { to: self.to, out: self.out.clone(), events: self.events.clone(), of: self.of, channel: self.channel.clone(), direct: self.direct.clone() }
    }

    /// The line is there, or no more (unless this match is over by now).
    fn set(&self, d: Option<Arc<RTCDataChannel>>) {
        let mut c = self.channel.lock().unwrap();
        if c.of == self.of {
            match d {
                Some(d) => drop(c.open.insert(self.to, d)),
                None => drop(c.open.remove(&self.to)),
            }
            self.direct.store(c.all(), Ordering::Relaxed);
        }
    }

    /// The data channel, once open, is the line.
    fn hear(&self, d: Arc<RTCDataChannel>) {
        let (me, d2) = (self.parts(), Arc::downgrade(&d));
        d.on_open(Box::new(move || {
            if let Some(d) = d2.upgrade() {
                me.set(Some(d));
            }
            Box::pin(async {})
        }));
        let (events, of) = (self.events.clone(), self.of);
        d.on_message(Box::new(move |m: DataChannelMessage| {
            if !m.is_string {
                let _ = events.send((of, Event::Packet(m.data.to_vec())));
            }
            Box::pin(async {})
        }));
        let me = self.parts();
        d.on_close(Box::new(move || {
            me.set(None);
            let _ = me.events.send((me.of, Event::Cut));
            Box::pin(async {})
        }));
    }
}
