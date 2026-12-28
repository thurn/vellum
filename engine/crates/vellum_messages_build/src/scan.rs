//! Reads Fluent files far enough to generate the message ids: each message's id,
//! its attributes, the `$variables` each uses, which variables select a plural, and which other
//! messages each refers to with `{ message-id }`. It is not a Fluent parser: the formatter crate
//! parses the files properly, and this scanner only needs what the generated Rust names.

use std::collections::{BTreeMap, BTreeSet};

/// One Fluent message: its value and attributes, and the variables declared above it with
/// `# client: picked, of`, which the client adds when it formats instead of the constructor.
#[derive(Debug, Default)]
pub struct Message {
    pub id: String,
    pub(crate) location: String,
    pub client: Vec<String>,
    pub value: Option<Pattern>,
    pub attributes: Vec<(String, Pattern)>,
}

/// What one pattern (a message's value or one attribute) uses.
#[derive(Debug, Default)]
pub struct Pattern {
    location: String,
    /// Variables in order of first use.
    pub vars: Vec<String>,
    /// Variables that select a variant (`{ $count -> ... }`), which are numbers.
    pub selectors: Vec<String>,
    /// Referenced messages and terms, as `id` or `id.attribute`.
    pub refs: Vec<String>,
}

/// One id the generator writes: a message's value (`id`) or one attribute (`id.attribute`),
/// with the variables its constructor takes, each marked `true` when it is a number.
#[derive(Debug)]
pub struct Constructor {
    pub key: String,
    pub(crate) location: String,
    pub params: Vec<(String, bool)>,
}

/// A message being read, with its value text and its attributes' names and texts.
struct Entry {
    message: Message,
    value: SourcePattern,
    attributes: Vec<(String, SourcePattern)>,
}

impl Entry {
    fn finish(self, file: &str) -> Result<Message, String> {
        let Self {
            mut message,
            value,
            attributes,
        } = self;
        if !value.text.trim().is_empty() {
            message.value = Some(value.scan(file, &message.id)?);
        }
        for (name, source) in attributes {
            let key = format!("{}.{name}", message.id);
            message.attributes.push((name, source.scan(file, &key)?));
        }
        if message.value.is_none() && message.attributes.is_empty() {
            return Err(format!(
                "{}: `{}` has no value or attributes",
                message.location, message.id
            ));
        }
        Ok(message)
    }
}

struct SourcePattern {
    line: usize,
    text: String,
}

impl SourcePattern {
    fn scan(&self, file: &str, key: &str) -> Result<Pattern, String> {
        let location = format!("{file}:{}", self.line);
        let mut scanned =
            pattern(&self.text).map_err(|error| format!("{location}: `{key}` {error}"))?;
        scanned.location = location;
        Ok(scanned)
    }
}

/// Scans one file's text. `file` names it in errors.
pub fn scan(file: &str, text: &str) -> Result<Vec<Message>, String> {
    // Each entry is a message with its value text and attribute texts, scanned once it ends.
    let mut entries: Vec<Entry> = Vec::new();
    let mut comments: Vec<String> = Vec::new();
    let mut open = false;
    for (number, line) in text.lines().enumerate() {
        let at = || format!("{file}:{}", number + 1);
        if line.starts_with('#') {
            open = false;
            comments.push(line.to_owned());
        } else if line.trim().is_empty() {
            comments.clear();
            if let Some(entry) = entries.last_mut().filter(|_| open) {
                push_line(entry, "");
            }
        } else if line.starts_with([' ', '\t']) {
            let Some(entry) = entries.last_mut().filter(|_| open) else {
                return Err(format!("{}: an indented line belongs to no message", at()));
            };
            let trimmed = line.trim_start();
            // Fluent reads `#` as a comment only in a line's first column.
            if trimmed.starts_with('#') {
                return Err(format!(
                    "{}: an indented `#` line is part of the message's text, which players see: \
                     move the comment above the message, or write `{{ \"#\" }}` for the character",
                    at()
                ));
            }
            match trimmed
                .strip_prefix('.')
                .and_then(|rest| rest.split_once('='))
            {
                Some((name, rest)) if is_ident(name.trim()) => {
                    entry.attributes.push((
                        name.trim().to_owned(),
                        SourcePattern {
                            line: number + 1,
                            text: rest.to_owned(),
                        },
                    ));
                }
                _ => push_line(entry, trimmed),
            }
        } else {
            let Some((id, rest)) = line.split_once('=') else {
                return Err(format!("{}: expected `id = text`", at()));
            };
            let id = id.trim();
            open = true;
            if !is_ident(id.strip_prefix('-').unwrap_or(id)) {
                return Err(format!("{}: `{id}` is not a Fluent identifier", at()));
            }
            let client = comments
                .iter()
                .filter_map(|comment| comment.strip_prefix("# client:"))
                .flat_map(|names| names.split(','))
                .map(|name| name.trim().trim_start_matches('$').to_owned())
                .filter(|name| !name.is_empty())
                .collect();
            let message = Message {
                id: id.to_owned(),
                location: at(),
                client,
                ..Message::default()
            };
            entries.push(Entry {
                message,
                value: SourcePattern {
                    line: number + 1,
                    text: rest.to_owned(),
                },
                attributes: Vec::new(),
            });
        }
        if !line.starts_with('#') {
            comments.clear();
        }
    }
    entries
        .into_iter()
        .map(|entry| entry.finish(file))
        .collect()
}

/// Works out each id's constructor from every file's messages, or says which message uses a
/// variable that nobody supplies, refers to a message that does not exist, or declares a client
/// variable that it never uses.
pub fn constructors(messages: &[Message]) -> Result<Vec<Constructor>, String> {
    let mut by_key: BTreeMap<String, (&Message, &Pattern)> = BTreeMap::new();
    let mut ids = BTreeSet::new();
    for message in messages {
        if !ids.insert(&message.id) {
            return Err(format!(
                "{}: `{}` is defined twice",
                message.location, message.id
            ));
        }
        let parts = message
            .value
            .iter()
            .map(|value| (message.id.clone(), value));
        let attributes = message
            .attributes
            .iter()
            .map(|(name, attribute)| (format!("{}.{name}", message.id), attribute));
        for (key, pattern) in parts.chain(attributes) {
            if by_key.insert(key.clone(), (message, pattern)).is_some() {
                return Err(format!("{}: `{key}` is defined twice", pattern.location));
            }
        }
    }
    let mut out = Vec::new();
    for message in messages {
        let mut used = Vec::new();
        let keys = message.value.iter().map(|_| message.id.clone()).chain(
            message
                .attributes
                .iter()
                .map(|(name, _)| format!("{}.{name}", message.id)),
        );
        for key in keys {
            let mut vars = Vec::new();
            resolve(&by_key, &key, &mut vars, &mut Vec::new())?;
            // Terms are local to Fluent. They keep their own arguments and have no Rust constructor.
            if key.starts_with('-') {
                continue;
            }
            used.extend(vars.iter().map(|(name, _, _)| name.clone()));
            let mut params = Vec::new();
            for (name, numeric, owner) in vars {
                if message.client.contains(&name) {
                    continue;
                }
                if owner != message.id && by_key[&owner].0.client.contains(&name) {
                    return Err(format!(
                        "{}: `{key}` uses `${name}` through `{{ {owner} }}`, where only the client \
                         supplies it, so no caller of `{key}`'s constructor can: declare it with \
                         `# client: {name}` above `{}`",
                        by_key[&key].1.location, message.id
                    ));
                }
                params.push((name, numeric));
            }
            out.push(Constructor {
                location: by_key[&key].1.location.clone(),
                key,
                params,
            });
        }
        if let Some(name) = message.client.iter().find(|name| !used.contains(name)) {
            return Err(format!(
                "{}: `{}` declares the client variable `${name}`, which it does not use",
                message.location, message.id
            ));
        }
    }
    Ok(out)
}

/// Adds the variables `key` uses, directly or through the messages it refers to, to `vars` as
/// (name, selects a plural, key of the message that uses it).
fn resolve(
    by_key: &BTreeMap<String, (&Message, &Pattern)>,
    key: &str,
    vars: &mut Vec<(String, bool, String)>,
    path: &mut Vec<String>,
) -> Result<(), String> {
    let (_, pattern) = by_key[key];
    if path.iter().any(|seen| seen == key) {
        return Err(format!(
            "{}: `{key}` refers to itself through {}",
            pattern.location,
            path.join(", ")
        ));
    }
    for name in &pattern.vars {
        let numeric = pattern.selectors.contains(name);
        match vars.iter_mut().find(|(seen, _, _)| seen == name) {
            Some(seen) => seen.1 |= numeric,
            None => vars.push((name.clone(), numeric, key.to_owned())),
        }
    }
    path.push(key.to_owned());
    for target in &pattern.refs {
        if !by_key.contains_key(target) {
            return Err(format!(
                "{}: `{key}` refers to `{target}`, which no file in this locale defines",
                pattern.location
            ));
        }
        if target.starts_with('-') {
            resolve(by_key, target, &mut Vec::new(), path)?;
        } else {
            resolve(by_key, target, vars, path)?;
        }
    }
    path.pop();
    Ok(())
}

fn push_line(entry: &mut Entry, line: &str) {
    let source = entry
        .attributes
        .last_mut()
        .map_or(&mut entry.value, |(_, source)| source);
    source.text.push('\n');
    source.text.push_str(line);
}

fn is_ident(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// Scans one pattern's text: plain text with `{ placeables }` in it.
fn pattern(text: &str) -> Result<Pattern, String> {
    let mut cursor = Cursor {
        chars: text.chars().collect(),
        at: 0,
    };
    let mut out = Pattern::default();
    cursor.text(&mut out, false)?;
    Ok(out)
}

struct Cursor {
    chars: Vec<char>,
    at: usize,
}

impl Cursor {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn next(&mut self) -> Option<char> {
        let next = self.peek();
        self.at += 1;
        next
    }

    fn skip_space(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn ident(&mut self) -> String {
        let start = self.at;
        while self
            .peek()
            .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    /// Text up to the end, or, in a variant, up to the select's `}` or the next variant key.
    fn text(&mut self, out: &mut Pattern, variant: bool) -> Result<(), String> {
        let mut line_start = true;
        while let Some(c) = self.peek() {
            match c {
                '}' if variant => return Ok(()),
                '[' | '*' if variant && line_start => return Ok(()),
                '{' => {
                    self.at += 1;
                    self.placeable(out)?;
                }
                '\n' => line_start = true,
                c if c.is_whitespace() => {}
                _ => line_start = false,
            }
            if c != '{' {
                self.at += 1;
            }
            if c == '{' || c == '}' {
                line_start = false;
            }
        }
        if variant {
            Err("a select has no closing `}`".into())
        } else {
            Ok(())
        }
    }

    /// One placeable, after its `{`, through its `}`.
    fn placeable(&mut self, out: &mut Pattern) -> Result<(), String> {
        let mut last_var = None;
        loop {
            self.skip_space();
            match self.next().ok_or("a placeable has no closing `}`")? {
                '}' => return Ok(()),
                '{' => self.placeable(out)?,
                '"' => loop {
                    match self.next().ok_or("a string has no closing `\"`")? {
                        '\\' => self.at += 1,
                        '"' => break,
                        _ => {}
                    }
                },
                '$' => {
                    let name = self.ident();
                    if !is_ident(&name) {
                        return Err(format!("invalid Fluent variable `${name}`"));
                    }
                    if !out.vars.contains(&name) {
                        out.vars.push(name.clone());
                    }
                    last_var = Some(name);
                }
                '-' if self.peek() == Some('>') => {
                    self.at += 1;
                    if let Some(name) = last_var.take().filter(|name| !out.selectors.contains(name))
                    {
                        out.selectors.push(name);
                    }
                    return self.variants(out);
                }
                c if c.is_ascii_alphabetic()
                    || (c == '-' && self.peek().is_some_and(|next| next.is_ascii_alphabetic())) =>
                {
                    self.at -= 1;
                    let mut name = self.ident();
                    if self.peek() == Some('.') {
                        self.at += 1;
                        name = format!("{name}.{}", self.ident());
                    }
                    self.skip_space();
                    // A function (`NUMBER(...)`) or a named argument (`style: "percent"`).
                    if (name.starts_with('-') || !matches!(self.peek(), Some('(' | ':')))
                        && !out.refs.contains(&name)
                    {
                        out.refs.push(name);
                    }
                }
                _ => {}
            }
        }
    }

    /// The variants of a select, after its `->`, through its `}`.
    fn variants(&mut self, out: &mut Pattern) -> Result<(), String> {
        loop {
            self.skip_space();
            match self.next().ok_or("a select has no closing `}`")? {
                '}' => return Ok(()),
                '*' => {}
                '[' => {
                    while self.next().ok_or("a variant key has no closing `]`")? != ']' {}
                    self.text(out, true)?;
                }
                c => return Err(format!("expected a variant key, found `{c}`")),
            }
        }
    }
}
