//! Just enough JSON for the lobby server's messages.

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

static NULL: Json = Json::Null;

impl Json {
    pub fn parse(s: &str) -> Option<Json> {
        let mut p = P { s: s.as_bytes(), i: 0 };
        let v = p.value(0)?;
        p.space();
        (p.i == p.s.len()).then_some(v)
    }

    pub fn get(&self, key: &str) -> &Json {
        match self {
            Json::Obj(v) => v.iter().find(|e| e.0 == key).map_or(&NULL, |e| &e.1),
            _ => &NULL,
        }
    }
    pub fn has(&self, key: &str) -> bool {
        *self.get(key) != Json::Null
    }
    pub fn str(&self, key: &str) -> String {
        match self.get(key) {
            Json::Str(s) => s.clone(),
            _ => String::new(),
        }
    }
    pub fn num(&self, key: &str) -> i32 {
        match self.get(key) {
            Json::Num(n) => *n as i32,
            _ => 0,
        }
    }
    pub fn bool(&self, key: &str) -> bool {
        *self.get(key) == Json::Bool(true)
    }
    pub fn list(&self, key: &str) -> &[Json] {
        match self.get(key) {
            Json::Arr(v) => v,
            _ => &[],
        }
    }
}

/// `s` as a JSON string.
pub fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => o.extend(['\\', c]),
            c if c < ' ' => {}
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

struct P<'a> {
    s: &'a [u8],
    i: usize,
}

impl P<'_> {
    fn space(&mut self) {
        while self.s.get(self.i).is_some_and(|b| b.is_ascii_whitespace()) {
            self.i += 1;
        }
    }
    fn eat(&mut self, b: u8) -> bool {
        self.space();
        let hit = self.s.get(self.i) == Some(&b);
        self.i += hit as usize;
        hit
    }
    fn word(&mut self, w: &str, v: Json) -> Option<Json> {
        let hit = self.s[self.i..].starts_with(w.as_bytes());
        self.i += w.len();
        hit.then_some(v)
    }
    fn value(&mut self, deep: u32) -> Option<Json> {
        self.space();
        if deep > 16 {
            return None;
        }
        match *self.s.get(self.i)? {
            b'n' => self.word("null", Json::Null),
            b't' => self.word("true", Json::Bool(true)),
            b'f' => self.word("false", Json::Bool(false)),
            b'"' => self.string().map(Json::Str),
            b'[' => {
                self.i += 1;
                let mut v = vec![];
                if self.eat(b']') {
                    return Some(Json::Arr(v));
                }
                loop {
                    v.push(self.value(deep + 1)?);
                    if self.eat(b']') {
                        return Some(Json::Arr(v));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            b'{' => {
                self.i += 1;
                let mut v = vec![];
                if self.eat(b'}') {
                    return Some(Json::Obj(v));
                }
                loop {
                    self.space();
                    let k = self.string()?;
                    if !self.eat(b':') {
                        return None;
                    }
                    v.push((k, self.value(deep + 1)?));
                    if self.eat(b'}') {
                        return Some(Json::Obj(v));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            _ => {
                let from = self.i;
                while self.s.get(self.i).is_some_and(|b| b"+-.eE0123456789".contains(b)) {
                    self.i += 1;
                }
                std::str::from_utf8(&self.s[from..self.i]).ok()?.parse().ok().map(Json::Num)
            }
        }
    }
    fn string(&mut self) -> Option<String> {
        if self.s.get(self.i) != Some(&b'"') {
            return None;
        }
        self.i += 1;
        let mut o = vec![];
        loop {
            let b = *self.s.get(self.i)?;
            self.i += 1;
            match b {
                b'"' => return String::from_utf8(o).ok(),
                b'\\' => {
                    let e = *self.s.get(self.i)?;
                    self.i += 1;
                    match e {
                        b'n' | b't' | b'r' | b'b' | b'f' => o.push(b' '),
                        b'u' => {
                            let h = std::str::from_utf8(self.s.get(self.i..self.i + 4)?).ok()?;
                            let c = char::from_u32(u32::from_str_radix(h, 16).ok()?).unwrap_or('?');
                            self.i += 4;
                            o.extend(c.to_string().bytes());
                        }
                        e => o.push(e),
                    }
                }
                b => o.push(b),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads() {
        let j = Json::parse(r#"{"t":"room", "n":-3,"on":true,"l":[{"a":"x\"A"},[]],"z":null}"#).unwrap();
        assert_eq!(j.str("t"), "room");
        assert_eq!(j.num("n"), -3);
        assert!(j.bool("on") && !j.has("z"));
        assert_eq!(j.list("l")[0].str("a"), "x\"A");
        assert_eq!(Json::parse(&quote("a\"b\\")), Some(Json::Str("a\"b\\".into())));
        for bad in ["", "{", "[1,", "\"", "{\"a\"}", "tru", "1 2"] {
            assert!(Json::parse(bad).is_none(), "{bad}");
        }
    }
}
