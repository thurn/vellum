//! Zsh-style console line editor state machine shared by the overlay and `vl console`.

use crate::complete::{Completer, CompletionContext, Item};
use crate::history::History;
use crate::parse::{MAX_COMMAND_BYTES, expand_bang};

/// A keyboard or clipboard input event handled by [`LineEditor`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Backspace,
    Delete,
    Tab,
    BackTab,
    Enter,
    Escape,
    CtrlA,
    CtrlE,
    CtrlW,
    CtrlU,
    CtrlK,
    CtrlY,
    CtrlC,
    CtrlL,
    CtrlR,
    CtrlV,
    AltLeft,
    AltRight,
    AltB,
    AltF,
    AltBackspace,
    CmdLeft,
    CmdRight,
    CmdV,
    Paste(String),
}

/// Action requested of the host (overlay or terminal) after handling a [`Key`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAction {
    /// Only editor state changed.
    None,
    /// The user pressed Enter; run this command line.
    Submit(String),
    /// The user pressed Ctrl+L; clear the scrollback output.
    ClearScrollback,
    /// The user pressed Escape, `` ` ``, or `~` on an empty line; close the console.
    Close,
    /// The user pressed Ctrl+V or Cmd+V; host should read clipboard and call [`LineEditor::paste`].
    RequestPaste,
}

/// The candidates a Tab cycle steps through, replacing one word of the buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionMenu {
    /// Byte start of the replaced token in the buffer.
    pub replace_start: usize,
    /// Current byte length of the replaced token in the buffer.
    pub current_len: usize,
    /// Candidate items in cycling order.
    pub items: Vec<Item>,
    /// Index of the candidate now in the buffer, or `None` while none is (a phone's strip of
    /// candidates offered before one is tapped).
    pub selected: Option<usize>,
}

/// Active `Ctrl+R` incremental reverse-search state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReverseSearch {
    /// Substring query typed by the user.
    pub query: String,
    /// Buffer before entering reverse search.
    pub saved_buffer: String,
    /// Cursor before entering reverse search.
    pub saved_cursor: usize,
    /// Index into `history.entries()` of the current match, if any.
    pub matched_index: Option<usize>,
}

#[derive(Clone, Debug)]
struct HistoryNav {
    prefix: String,
    saved_buffer: String,
    saved_cursor: usize,
    /// Indices into `history.entries()`, newest first.
    matches: Vec<usize>,
    /// Current position in `matches`.
    pos: usize,
}

/// Stateful line editor with zsh-autosuggestions ghost text, prefix history search,
/// incremental `Ctrl+R`, Tab cycling through candidates, word motions, and kill/yank.
#[derive(Clone, Debug, Default)]
pub struct LineEditor {
    buffer: String,
    cursor: usize,
    history: History,
    history_nav: Option<HistoryNav>,
    reverse_search: Option<ReverseSearch>,
    completion: Option<CompletionMenu>,
    kill_buffer: String,
}

impl LineEditor {
    /// Creates a line editor with an empty buffer and default history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a line editor preloaded with `history`.
    pub fn with_history(history: History) -> Self {
        Self {
            history,
            ..Self::default()
        }
    }

    /// Current input text.
    pub fn buffer(&self) -> &str {
        &self.buffer
    }

    /// Current cursor position as a UTF-8 byte offset in [`Self::buffer`].
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    /// Command history.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Mutable access to command history.
    pub fn history_mut(&mut self) -> &mut History {
        &mut self.history
    }

    /// Active completion menu, if one is open.
    pub fn completion_menu(&self) -> Option<&CompletionMenu> {
        self.completion.as_ref()
    }

    /// Active incremental reverse-search state, if open.
    pub fn reverse_search(&self) -> Option<&ReverseSearch> {
        self.reverse_search.as_ref()
    }

    /// Last killed text (for `Ctrl+Y`).
    pub fn kill_buffer(&self) -> &str {
        &self.kill_buffer
    }

    /// Returns the ghost text: the dim rest of a suggested line, drawn after the cursor and
    /// accepted with Right or End.
    ///
    /// The newest history line that starts with the buffer and names a registered command wins
    /// over the grammar's first completion, so a mistyped line never comes back as a
    /// suggestion. Ghost text is only shown when the buffer is non-empty, the cursor is at the
    /// end of the line, no Tab cycle is under way, and reverse search is inactive.
    pub fn ghost_text<C>(
        &self,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
    ) -> Option<String> {
        if self.buffer.is_empty()
            || self.cursor != self.buffer.len()
            || self.reverse_search.is_some()
            || self.completion.is_some()
        {
            return None;
        }
        if let Some(entry) = (self.history.entries().iter().rev()).find(|entry| {
            entry.starts_with(&self.buffer)
                && entry.len() > self.buffer.len()
                && completer.knows(entry)
        }) {
            return Some(entry[self.buffer.len()..].to_owned());
        }
        let completions = completer.complete(&self.buffer, self.cursor, ctx);
        let first = completions.items.first()?;
        let typed = &self.buffer[completions.replace.clone()];
        if first.text.len() > typed.len()
            && first.text.is_char_boundary(typed.len())
            && first.text[..typed.len()].eq_ignore_ascii_case(typed)
        {
            Some(first.text[typed.len()..].to_owned())
        } else {
            None
        }
    }

    /// Moves the cursor to the character boundary at or before byte `at`, as a click in the
    /// input line does. Ends any Tab cycle or history walk.
    pub fn set_cursor(&mut self, at: usize) {
        self.dismiss_transient();
        let mut at = at.min(self.buffer.len());
        while !self.buffer.is_char_boundary(at) {
            at -= 1;
        }
        self.cursor = at;
    }

    /// Inserts pasted text at the cursor, replacing embedded newlines with spaces and
    /// truncating to keep the buffer within [`MAX_COMMAND_BYTES`].
    pub fn paste(&mut self, text: &str) {
        self.dismiss_transient();
        let budget = MAX_COMMAND_BYTES.saturating_sub(self.buffer.len());
        let mut sanitized = String::with_capacity(text.len().min(budget));
        for c in text.chars() {
            let c = if c == '\n' || c == '\r' { ' ' } else { c };
            if sanitized.len() + c.len_utf8() > budget {
                break;
            }
            sanitized.push(c);
        }
        self.buffer.insert_str(self.cursor, &sanitized);
        self.cursor += sanitized.len();
    }

    /// Replaces the entire buffer with `text` (used by phone native text fields), truncating
    /// to [`MAX_COMMAND_BYTES`], and moves the cursor to the end.
    pub fn replace_text(&mut self, text: &str) {
        self.dismiss_transient();
        self.buffer.clear();
        for c in text.chars() {
            let c = if c == '\n' || c == '\r' { ' ' } else { c };
            if self.buffer.len() + c.len_utf8() > MAX_COMMAND_BYTES {
                break;
            }
            self.buffer.push(c);
        }
        self.cursor = self.buffer.len();
    }

    /// Applies the completion at `index`, either from the active completion menu or from fresh
    /// completions at the current cursor.
    pub fn pick_completion<C>(
        &mut self,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
        index: usize,
    ) -> bool {
        if let Some(menu) = &mut self.completion {
            let Some(item) = menu.items.get(index) else {
                return false;
            };
            let text = item.text.clone();
            let start = menu.replace_start;
            let end = start + menu.current_len;
            if self.buffer.len() - (end - start) + text.len() > MAX_COMMAND_BYTES {
                return false;
            }
            self.buffer.replace_range(start..end, &text);
            menu.current_len = text.len();
            menu.selected = Some(index);
            self.cursor = start + text.len();
            return true;
        }
        let completions = completer.complete(&self.buffer, self.cursor, ctx);
        let Some(item) = completions.items.get(index) else {
            return false;
        };
        let start = completions.replace.start;
        let end = completions.replace.end;
        if self.buffer.len() - (end - start) + item.text.len() > MAX_COMMAND_BYTES {
            return false;
        }
        self.buffer.replace_range(start..end, &item.text);
        self.cursor = start + item.text.len();
        true
    }

    /// Handles one key event and returns any action for the host to take.
    pub fn handle_key<C>(
        &mut self,
        key: Key,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
    ) -> EditorAction {
        if self.reverse_search.is_some() {
            return self.handle_reverse_search_key(key, completer, ctx);
        }

        match key {
            Key::Tab => {
                self.history_nav = None;
                self.handle_tab(completer, ctx, false);
                EditorAction::None
            }
            Key::BackTab => {
                self.history_nav = None;
                self.handle_tab(completer, ctx, true);
                EditorAction::None
            }
            Key::Up => {
                self.completion = None;
                self.history_up();
                EditorAction::None
            }
            Key::Down => {
                self.completion = None;
                self.history_down();
                EditorAction::None
            }
            Key::CtrlR => {
                self.completion = None;
                self.history_nav = None;
                self.start_reverse_search();
                EditorAction::None
            }
            Key::Enter => self.submit(),
            Key::Escape => {
                if self.completion.take().is_some() {
                    EditorAction::None
                } else if self.buffer.is_empty() {
                    EditorAction::Close
                } else {
                    EditorAction::None
                }
            }
            Key::CtrlC => {
                self.buffer.clear();
                self.cursor = 0;
                self.dismiss_transient();
                EditorAction::None
            }
            Key::CtrlL => EditorAction::ClearScrollback,
            Key::CtrlV | Key::CmdV => EditorAction::RequestPaste,
            Key::Paste(text) => {
                self.paste(&text);
                EditorAction::None
            }
            Key::Char(ch) => {
                if self.buffer.is_empty() && (ch == '`' || ch == '~') {
                    return EditorAction::Close;
                }
                self.dismiss_transient();
                if self.buffer.len() + ch.len_utf8() <= MAX_COMMAND_BYTES {
                    self.buffer.insert(self.cursor, ch);
                    self.cursor += ch.len_utf8();
                }
                EditorAction::None
            }
            other => {
                self.handle_motion_or_kill(&other, completer, ctx);
                EditorAction::None
            }
        }
    }

    fn handle_motion_or_kill<C>(
        &mut self,
        key: &Key,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
    ) {
        match key {
            Key::Left => {
                self.dismiss_transient();
                self.cursor = prev_char_boundary(&self.buffer, self.cursor);
            }
            Key::Right | Key::End => {
                self.completion = None;
                if self.cursor == self.buffer.len()
                    && let Some(ghost) = self.ghost_text(completer, ctx)
                {
                    self.history_nav = None;
                    self.append_capped(&ghost);
                    return;
                }
                self.history_nav = None;
                self.cursor = if *key == Key::Right {
                    next_char_boundary(&self.buffer, self.cursor)
                } else {
                    self.buffer.len()
                };
            }
            Key::Home | Key::CtrlA | Key::CmdLeft => {
                self.dismiss_transient();
                self.cursor = 0;
            }
            Key::CtrlE | Key::CmdRight => {
                self.dismiss_transient();
                self.cursor = self.buffer.len();
            }
            Key::AltLeft | Key::AltB => {
                self.dismiss_transient();
                self.cursor = prev_word_boundary(&self.buffer, self.cursor);
            }
            Key::AltRight => {
                self.completion = None;
                if self.cursor == self.buffer.len()
                    && let Some(ghost) = self.ghost_text(completer, ctx)
                {
                    self.history_nav = None;
                    let take = next_word_boundary(&ghost, 0);
                    self.append_capped(&ghost[..take]);
                    return;
                }
                self.history_nav = None;
                self.cursor = next_word_boundary(&self.buffer, self.cursor);
            }
            Key::AltF => {
                self.dismiss_transient();
                self.cursor = next_word_boundary(&self.buffer, self.cursor);
            }
            Key::Backspace => {
                self.dismiss_transient();
                if self.cursor > 0 {
                    let prev = prev_char_boundary(&self.buffer, self.cursor);
                    self.buffer.drain(prev..self.cursor);
                    self.cursor = prev;
                }
            }
            Key::Delete => {
                self.dismiss_transient();
                if self.cursor < self.buffer.len() {
                    let next = next_char_boundary(&self.buffer, self.cursor);
                    self.buffer.drain(self.cursor..next);
                }
            }
            Key::CtrlW | Key::AltBackspace => {
                self.dismiss_transient();
                let start = prev_word_boundary(&self.buffer, self.cursor);
                if start < self.cursor {
                    self.kill_buffer = self.buffer.drain(start..self.cursor).collect();
                    self.cursor = start;
                }
            }
            Key::CtrlU => {
                self.dismiss_transient();
                if self.cursor > 0 {
                    self.kill_buffer = self.buffer.drain(0..self.cursor).collect();
                    self.cursor = 0;
                }
            }
            Key::CtrlK => {
                self.dismiss_transient();
                if self.cursor < self.buffer.len() {
                    self.kill_buffer = self.buffer.drain(self.cursor..).collect();
                }
            }
            Key::CtrlY => {
                self.dismiss_transient();
                if !self.kill_buffer.is_empty() {
                    let budget = MAX_COMMAND_BYTES.saturating_sub(self.buffer.len());
                    let slice = truncate_utf8(&self.kill_buffer, budget);
                    self.buffer.insert_str(self.cursor, slice);
                    self.cursor += slice.len();
                }
            }
            _ => {}
        }
    }

    fn append_capped(&mut self, text: &str) {
        let budget = MAX_COMMAND_BYTES.saturating_sub(self.buffer.len());
        self.buffer.push_str(truncate_utf8(text, budget));
        self.cursor = self.buffer.len();
    }

    fn dismiss_transient(&mut self) {
        self.completion = None;
        self.history_nav = None;
    }

    fn submit(&mut self) -> EditorAction {
        self.dismiss_transient();
        let raw = std::mem::take(&mut self.buffer);
        self.cursor = 0;
        let skip_history = raw.starts_with(' ');
        let submitted = expand_bang(&raw, self.history.last()).unwrap_or(raw);
        if !skip_history {
            self.history.push(&submitted);
        }
        EditorAction::Submit(submitted)
    }

    fn handle_tab<C>(
        &mut self,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
        reverse: bool,
    ) {
        if let Some(menu) = &mut self.completion {
            if menu.items.is_empty() {
                self.completion = None;
                return;
            }
            let len = menu.items.len();
            let next = match (menu.selected, reverse) {
                (None, false) => 0,
                (None, true) => len - 1,
                (Some(idx), false) => (idx + 1) % len,
                (Some(idx), true) => (idx + len - 1) % len,
            };
            let text = menu.items[next].text.clone();
            let start = menu.replace_start;
            let end = start + menu.current_len;
            self.buffer.replace_range(start..end, &text);
            menu.current_len = text.len();
            menu.selected = Some(next);
            self.cursor = start + text.len();
            return;
        }

        let completions = completer.complete(&self.buffer, self.cursor, ctx);
        if completions.items.is_empty() {
            return;
        }
        let start = completions.replace.start;

        if completions.items.len() == 1 {
            let text = &completions.items[0].text;
            self.buffer.replace_range(completions.replace, text);
            self.cursor = start + text.len();
            return;
        }

        // Several candidates: like zsh's `menu-complete`, the word becomes the first candidate
        // (the last with Shift+Tab), and each further Tab replaces it with the next one.
        let first = if reverse {
            completions.items.len() - 1
        } else {
            0
        };
        let text = completions.items[first].text.clone();
        self.buffer.replace_range(completions.replace, &text);
        self.cursor = start + text.len();
        self.completion = Some(CompletionMenu {
            replace_start: start,
            current_len: text.len(),
            items: completions.items,
            selected: Some(first),
        });
    }

    fn history_up(&mut self) {
        if let Some(nav) = &mut self.history_nav {
            if nav.pos + 1 < nav.matches.len() {
                nav.pos += 1;
                let entry = self.history.entries()[nav.matches[nav.pos]].clone();
                let keep_cursor = if nav.prefix.is_empty() {
                    entry.len()
                } else {
                    nav.saved_cursor.min(entry.len())
                };
                self.buffer = entry;
                self.cursor = keep_cursor;
            }
            return;
        }

        let prefix = self.buffer.clone();
        let matches: Vec<usize> = self
            .history
            .entries()
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, entry)| prefix.is_empty() || entry.starts_with(&prefix))
            .map(|(idx, _)| idx)
            .collect();
        if matches.is_empty() {
            return;
        }

        let saved_cursor = self.cursor;
        let entry = self.history.entries()[matches[0]].clone();
        let keep_cursor = if prefix.is_empty() {
            entry.len()
        } else {
            saved_cursor.min(entry.len())
        };
        self.history_nav = Some(HistoryNav {
            prefix,
            saved_buffer: self.buffer.clone(),
            saved_cursor,
            matches,
            pos: 0,
        });
        self.buffer = entry;
        self.cursor = keep_cursor;
    }

    fn history_down(&mut self) {
        let Some(nav) = &mut self.history_nav else {
            return;
        };
        if nav.pos == 0 {
            let nav = self.history_nav.take().expect("checked Some");
            self.buffer = nav.saved_buffer;
            self.cursor = nav.saved_cursor;
        } else {
            nav.pos -= 1;
            let entry = self.history.entries()[nav.matches[nav.pos]].clone();
            let keep_cursor = if nav.prefix.is_empty() {
                entry.len()
            } else {
                nav.saved_cursor.min(entry.len())
            };
            self.buffer = entry;
            self.cursor = keep_cursor;
        }
    }

    fn start_reverse_search(&mut self) {
        let matched_index = self.history.entries().len().checked_sub(1);
        let search = ReverseSearch {
            query: String::new(),
            saved_buffer: self.buffer.clone(),
            saved_cursor: self.cursor,
            matched_index,
        };
        if let Some(idx) = matched_index {
            self.buffer = self.history.entries()[idx].clone();
            self.cursor = self.buffer.len();
        }
        self.reverse_search = Some(search);
    }

    fn handle_reverse_search_key<C>(
        &mut self,
        key: Key,
        completer: &Completer<'_, C>,
        ctx: &dyn CompletionContext,
    ) -> EditorAction {
        match key {
            Key::CtrlR => {
                if let Some(search) = &mut self.reverse_search {
                    let before = search.matched_index.unwrap_or(self.history.entries().len());
                    if let Some(idx) =
                        find_older_match(self.history.entries(), &search.query, before)
                    {
                        search.matched_index = Some(idx);
                        self.buffer = self.history.entries()[idx].clone();
                        self.cursor = self.buffer.len();
                    }
                }
                EditorAction::None
            }
            Key::Char(ch) => {
                if let Some(search) = &mut self.reverse_search {
                    if search.query.len() + ch.len_utf8() <= MAX_COMMAND_BYTES {
                        search.query.push(ch);
                    }
                    let start = self.history.entries().len();
                    search.matched_index =
                        find_older_match(self.history.entries(), &search.query, start);
                    if let Some(idx) = search.matched_index {
                        self.buffer =
                            truncate_utf8(&self.history.entries()[idx], MAX_COMMAND_BYTES)
                                .to_owned();
                        self.cursor = self.buffer.len();
                    }
                }
                EditorAction::None
            }
            Key::Backspace => {
                if let Some(search) = &mut self.reverse_search {
                    search.query.pop();
                    let start = self.history.entries().len();
                    search.matched_index =
                        find_older_match(self.history.entries(), &search.query, start);
                    if let Some(idx) = search.matched_index {
                        self.buffer = self.history.entries()[idx].clone();
                        self.cursor = self.buffer.len();
                    }
                }
                EditorAction::None
            }
            Key::Escape | Key::CtrlC => {
                if let Some(search) = self.reverse_search.take() {
                    self.buffer = search.saved_buffer;
                    self.cursor = search.saved_cursor;
                }
                EditorAction::None
            }
            Key::Enter => {
                self.reverse_search = None;
                self.submit()
            }
            other => {
                self.reverse_search = None;
                self.handle_key(other, completer, ctx)
            }
        }
    }
}

fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

fn find_older_match(entries: &[String], query: &str, before_index: usize) -> Option<usize> {
    if before_index == 0 {
        return None;
    }
    let end = before_index.min(entries.len());
    (0..end).rev().find(|&idx| {
        query.is_empty()
            || entries[idx]
                .to_ascii_lowercase()
                .contains(&query.to_ascii_lowercase())
    })
}

fn prev_char_boundary(s: &str, cursor: usize) -> usize {
    if cursor == 0 {
        return 0;
    }
    s[..cursor]
        .char_indices()
        .next_back()
        .map_or(0, |(idx, _)| idx)
}

fn next_char_boundary(s: &str, cursor: usize) -> usize {
    if cursor >= s.len() {
        return s.len();
    }
    s[cursor..]
        .chars()
        .next()
        .map_or(s.len(), |ch| cursor + ch.len_utf8())
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_' || ch == '-' || ch == '@' || ch == '#'
}

fn prev_word_boundary(s: &str, cursor: usize) -> usize {
    let mut i = cursor;
    while i > 0 {
        let prev = prev_char_boundary(s, i);
        let ch = s[prev..i].chars().next().expect("valid char");
        if is_word_char(ch) {
            break;
        }
        i = prev;
    }
    while i > 0 {
        let prev = prev_char_boundary(s, i);
        let ch = s[prev..i].chars().next().expect("valid char");
        if !is_word_char(ch) {
            break;
        }
        i = prev;
    }
    i
}

fn next_word_boundary(s: &str, cursor: usize) -> usize {
    let mut i = cursor;
    while i < s.len() {
        let ch = s[i..].chars().next().expect("valid char");
        if is_word_char(ch) {
            break;
        }
        i += ch.len_utf8();
    }
    while i < s.len() {
        let ch = s[i..].chars().next().expect("valid char");
        if !is_word_char(ch) {
            break;
        }
        i += ch.len_utf8();
    }
    i
}
