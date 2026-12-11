//! What is new in the game, for the players: after an update, what came
//! with it; and while an older build runs, that there is a newer one.
//! app/news.json has it all, the newest first: the build's own copy is in
//! the program, the one at the site (web/deploy.sh puts it there) tells
//! of what came since.

use super::json::Json;

const OWN: &str = include_str!("../../news.json");

/// Entries: their numbers, what they say, and whether the window's
/// release has it.
fn entries(text: &str) -> Vec<(i32, Vec<String>, bool)> {
    let Some(j) = Json::parse(text) else { return vec![] };
    let line = |l: &Json| if let Json::Str(s) = l { Some(super::printable(s)) } else { None };
    j.list("news").iter().map(|e| (e.num("id"), e.list("what").iter().filter_map(line).collect(), e.bool("native"))).collect()
}

/// Something to tell.
pub(super) struct Tell {
    /// There is a newer build (else: what came with this one).
    pub update: bool,
    pub lines: Vec<String>,
    /// The newest entry of it.
    pub id: i32,
}

#[derive(Default)]
pub(super) struct News {
    pub next: Option<Tell>,
    /// The newest told of.
    told: i32,
}

impl News {
    /// This build's newest.
    pub fn own() -> i32 {
        entries(OWN).iter().map(|e| e.0).max().unwrap_or(0)
    }

    /// The player last saw what came with entry `seen`.
    pub fn seen(&mut self, seen: i32) {
        self.queue(OWN, seen, false, false);
    }

    /// The site's copy; `native`: the window's, which is updated only by
    /// its own releases.
    pub fn live(&mut self, text: &str, native: bool) {
        self.queue(text, Self::own().max(self.told), native, true);
    }

    fn queue(&mut self, text: &str, after: i32, native: bool, update: bool) {
        let new: Vec<_> = entries(text).into_iter().filter(|e| e.0 > after).collect();
        // (The window's newest release has all before it.)
        let Some(id) = new.iter().filter(|e| !native || e.2).map(|e| e.0).max() else { return };
        let lines = new.into_iter().filter(|e| e.0 <= id).flat_map(|e| e.1).collect();
        self.next = Some(Tell { update, lines, id });
    }

    pub fn take(&mut self) -> Option<Tell> {
        let t = self.next.take()?;
        self.told = self.told.max(t.id);
        Some(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_once() {
        assert!(News::own() > 0);
        let mut n = News::default();
        n.seen(News::own());
        assert!(n.take().is_none());
        n.seen(0);
        assert!(n.take().is_some_and(|t| !t.update && !t.lines.is_empty()));
        n.live(OWN, false);
        assert!(n.take().is_none());
        let newer = r#"{"news":[{"id":902,"what":["c"]},{"id":901,"native":true,"what":["b"]},{"id":0,"what":["a"]}]}"#;
        n.live(newer, true);
        let t = n.take().unwrap();
        assert_eq!((t.id, t.lines, t.update), (901, vec!["b".to_string()], true));
        n.live(newer, true);
        assert!(n.take().is_none());
        n.live(newer, false);
        assert_eq!(n.take().unwrap().lines, ["c"]);
        n.live("<html>", false);
        assert!(n.take().is_none());
    }
}
