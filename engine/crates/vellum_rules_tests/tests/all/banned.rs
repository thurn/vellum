//! Determinism (architecture §14): no randomly seeded hashing, no clocks, no hidden global
//! state in the engine crates.

use std::path::{Path, PathBuf};

const POLICY_PATH: &str = "data/engine-banned.json";

struct Policy {
    directories: Vec<String>,
    banned: Vec<String>,
    exempt: Vec<(String, String)>,
}

struct JsonScanner<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> JsonScanner<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect(&mut self, expected: u8) {
        self.skip_ws();
        assert_eq!(self.bytes.get(self.pos).copied(), Some(expected));
        self.pos += 1;
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn read_string(&mut self) -> String {
        self.expect(b'"');
        let mut out = Vec::new();
        while let Some(&b) = self.bytes.get(self.pos) {
            self.pos += 1;
            match b {
                b'"' => return String::from_utf8(out).unwrap(),
                b'\\' => {
                    let esc = self.bytes[self.pos];
                    self.pos += 1;
                    match esc {
                        b'"' | b'\\' | b'/' => out.push(esc),
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        other => panic!("unsupported JSON escape \\{}", other as char),
                    }
                }
                other => out.push(other),
            }
        }
        panic!("unterminated JSON string");
    }

    fn read_string_array(&mut self) -> Vec<String> {
        self.expect(b'[');
        let mut out = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return out;
        }
        loop {
            out.push(self.read_string());
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return out;
                }
                other => panic!("expected ',' or ']' in array, got {other:?}"),
            }
        }
    }

    fn read_exempt_array(&mut self) -> Vec<(String, String)> {
        self.expect(b'[');
        let mut out = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return out;
        }
        loop {
            self.expect(b'{');
            let mut path = None;
            let mut name = None;
            if self.peek() != Some(b'}') {
                loop {
                    let key = self.read_string();
                    self.expect(b':');
                    let val = self.read_string();
                    match key.as_str() {
                        "path" => path = Some(val),
                        "name" => name = Some(val),
                        _ => {}
                    }
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => break,
                        other => panic!("expected ',' or '}}' in object, got {other:?}"),
                    }
                }
            }
            self.expect(b'}');
            out.push((path.unwrap(), name.unwrap()));
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return out;
                }
                other => panic!("expected ',' or ']' in exempt array, got {other:?}"),
            }
        }
    }
}

fn parse_policy(text: &str) -> Policy {
    let mut s = JsonScanner::new(text);
    let mut directories = None;
    let mut banned = None;
    let mut exempt = None;
    s.expect(b'{');
    if s.peek() != Some(b'}') {
        loop {
            let key = s.read_string();
            s.expect(b':');
            match key.as_str() {
                "directories" => directories = Some(s.read_string_array()),
                "banned" => banned = Some(s.read_string_array()),
                "exempt" => exempt = Some(s.read_exempt_array()),
                other => panic!("unexpected key in {POLICY_PATH}: {other}"),
            }
            match s.peek() {
                Some(b',') => s.pos += 1,
                Some(b'}') => break,
                other => panic!("expected ',' or '}}' in root object, got {other:?}"),
            }
        }
    }
    s.expect(b'}');
    Policy {
        directories: directories.unwrap(),
        banned: banned.unwrap(),
        exempt: exempt.unwrap(),
    }
}

/// The engine crates' sources, without this file, which has to name what it bans.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") && !path.ends_with(file!()) {
            out.push(path);
        }
    }
}

#[test]
fn the_engine_crates_use_no_banned_types() {
    let policy_text = vellum_test_files::read_to_string(POLICY_PATH).unwrap();
    let policy = parse_policy(&policy_text);
    let root = vellum_test_files::root().unwrap();
    let mut files = Vec::new();
    for dir in &policy.directories {
        // Opening the folder through the helper makes its whole tree an input of this test;
        // `sources` then walks it.
        vellum_test_files::read_dir(dir).unwrap();
        sources(&root.join(dir), &mut files);
    }
    assert!(files.len() > 10);
    let mut found = Vec::new();
    for file in &files {
        let text = std::fs::read_to_string(file).unwrap();
        for banned in &policy.banned {
            let exempt = policy
                .exempt
                .iter()
                .any(|(name, allowed)| file.ends_with(name) && allowed == banned);
            if text.contains(banned.as_str()) && !exempt {
                found.push(format!("{}: {banned}", file.display()));
            }
        }
    }
    assert!(found.is_empty(), "banned in the engine crates: {found:#?}");
}
