//! The debug console overlay feature: drives `vellum_console::LineEditor` from keyboard and
//! pointer input, renders the drop-down (desktop) or above-keyboard (phone) overlay, freezes
//! the table clock while open, and exchanges command lines/replies with `ConsoleService` through
//! `Request::ConsoleRun` and `Input::ConsoleReply`.

mod context;
mod view;

use std::collections::VecDeque;

use kit_base::data::profiles::SizeClass;
use kit_frame::frame::Role;
use kit_scene::input::KeyResponse;
use kit_scene::{Context, Feature};
use kit_ui::element::Element;
use kit_ui::input::{
    Button, Input as DeviceInput, Key, KeyCode, KeyPhase, PointerPhase, TextChange,
};
use vellum_console::{
    Completer, EditorAction, History, Key as ConsoleKey, Line, LineEditor, Registry, Reply, Span,
    TokenClass, highlight,
};
use vellum_messages::Msg;

use super::Client;
use super::features::CONSOLE;
use super::input::ScenePoint;
use crate::command::Request;

use context::ClientCompletionContext;

/// Maximum number of lines kept in the console's scrollback buffer.
pub const MAX_SCROLLBACK: usize = 500;
/// Name of the console's input text field element.
pub const CONSOLE_INPUT_FIELD: &str = "console-input";
/// Name of the console's scrollable transcript area.
pub const CONSOLE_SCROLLBACK: &str = "console-scrollback";

/// Registered feature type for the debug console overlay.
pub struct Console;

/// Actions routed to the console overlay feature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Open,
    PickCompletion(usize),
    /// Switches the desktop panel between its short and tall heights.
    ToggleTall,
}

/// Persistent state of the debug console overlay.
#[derive(Debug)]
#[allow(clippy::struct_excessive_bools)] // Each flag tracks an independent console overlay state.
pub struct State {
    pub open: bool,
    pub editor: LineEditor,
    pub scrollback: VecDeque<Line>,
    /// Swallows the OS text-insert event for backquote or tilde paired with a `Backquote` keydown
    /// that just opened or closed the console.
    suppress_backquote_text: bool,
    /// Table clock freeze state when the console froze the table itself (not already frozen by
    /// the bug report).
    frozen: Option<u64>,
    behind: u64,
    pub screen_open: bool,
    /// Cached save file names for `resume <save>` tab completion.
    saves: Vec<String>,
    /// Optional suggested command shown as ghost text when the input line is empty.
    suggestion: Option<String>,
    /// Times open decisions that have no clickable answer so the console can offer recovery.
    pub(super) soft_lock: game_probe::agent::soft_lock::RuntimeProbe,
    /// Whether the next frame should scroll the transcript to its bottom.
    scroll_to_bottom: bool,
    /// Whether the client is currently in recovery safe mode (Baseline tier and reduced motion).
    pub(super) in_recovery: bool,
    /// Whether the desktop panel covers most of the window rather than its top 40%, for
    /// commands with long output. Kept while the app runs.
    pub tall: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            editor: LineEditor::new(),
            scrollback: VecDeque::new(),
            suppress_backquote_text: false,
            frozen: None,
            behind: 0,
            screen_open: false,
            saves: Vec::new(),
            suggestion: None,
            soft_lock: game_probe::agent::soft_lock::RuntimeProbe::default(),
            scroll_to_bottom: false,
            in_recovery: false,
            tall: false,
        }
    }
}

impl State {
    /// Returns the table clock time, paused while the console holds its own freeze.
    #[must_use]
    pub fn table_time(&self, now: u64) -> u64 {
        self.frozen.unwrap_or(now.saturating_sub(self.behind))
    }

    #[must_use]
    pub fn frame_time(&self, table: u64) -> u64 {
        table + self.behind
    }

    fn push_line(&mut self, line: Line) {
        if self.scrollback.len() >= MAX_SCROLLBACK {
            self.scrollback.pop_front();
        }
        self.scrollback.push_back(line);
        self.scroll_to_bottom = true;
    }

    fn push_reply(&mut self, reply: Reply) {
        for line in reply.lines {
            self.push_line(line);
        }
    }

    fn freeze(&mut self, now: u64, screen_open: bool) {
        self.screen_open = screen_open;
        if self.frozen.is_none() {
            self.frozen = Some(now.saturating_sub(self.behind));
        }
    }

    fn unfreeze(&mut self, now: u64) {
        if let Some(at) = self.frozen.take() {
            self.behind = now.saturating_sub(at);
        }
    }
}

/// Requests emitted by the console feature to `Client`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleRequest {
    Open,
    PickCompletion(usize),
    ToggleTall,
}

impl Feature for Console {
    const SOURCE: &'static str = file!();

    type State = ();
    type Message = Message;
    type Inputs<'a> = ();
    type ViewKey = ();
    type Command = std::convert::Infallible;
    type Request = ConsoleRequest;

    fn update(
        _state: &mut (),
        message: &Message,
        context: &mut Context<Self::Command, Self::Request>,
    ) -> bool {
        match message {
            Message::Open => context.request(ConsoleRequest::Open),
            Message::PickCompletion(idx) => context.request(ConsoleRequest::PickCompletion(*idx)),
            Message::ToggleTall => context.request(ConsoleRequest::ToggleTall),
        }
        false
    }

    fn view_key(_state: &(), _inputs: &()) {}

    fn view(_state: &(), _inputs: ()) -> Element {
        // Rendered via `Client::compose_console` over the active screen and any open sheet.
        Element::new(Role::Region).name("console")
    }
}

impl Client {
    /// Whether the debug console overlay is currently open.
    #[must_use]
    pub fn console_open(&self) -> bool {
        self.features.console().open
    }

    /// Current text in the console's line editor buffer.
    #[must_use]
    pub fn console_buffer(&self) -> &str {
        self.features.console().editor.buffer()
    }

    /// Current ghost text suggestion for the console's input line, if any.
    #[must_use]
    pub fn console_ghost(&self) -> Option<String> {
        let registry = self.console_registry();
        let completer = Completer::new(&registry);
        let ctx = self.console_completion_context();
        let state = self.features.console();
        state.editor.ghost_text(&completer, &ctx).or_else(|| {
            let idle = state.editor.buffer().is_empty() && state.editor.reverse_search().is_none();
            idle.then(|| state.suggestion.clone()).flatten()
        })
    }

    /// Labels of the currently open completion menu, if any.
    #[must_use]
    pub fn console_completion_items(&self) -> Vec<String> {
        self.features
            .console()
            .editor
            .completion_menu()
            .map(|menu| menu.items.iter().map(|item| item.text.clone()).collect())
            .unwrap_or_default()
    }

    /// Index of the currently selected item in the completion menu, if any.
    #[must_use]
    pub fn console_completion_selected(&self) -> Option<usize> {
        self.features
            .console()
            .editor
            .completion_menu()
            .and_then(|menu| menu.selected)
    }

    /// Whether the desktop console panel is at its tall height.
    #[must_use]
    pub fn console_tall(&self) -> bool {
        self.features.console().tall
    }

    /// The console's caret, as a byte offset of [`Self::console_buffer`].
    #[must_use]
    pub fn console_cursor(&self) -> usize {
        self.features.console().editor.cursor()
    }

    /// Number of lines currently in the console's scrollback buffer.
    #[must_use]
    pub fn console_scrollback_len(&self) -> usize {
        self.features.console().scrollback.len()
    }

    /// The most recent line of console output, without color formatting.
    #[must_use]
    pub fn console_last_line(&self) -> Option<String> {
        self.features
            .console()
            .scrollback
            .back()
            .map(Line::to_plain_text)
    }

    /// Returns the paused table clock time when the console is holding a freeze.
    pub(super) fn console_frame(&self, now: u64) -> u64 {
        self.features.console().table_time(now)
    }

    /// Opens the debug console overlay, freezing the table if the bug report has not already
    /// frozen it.
    pub(super) fn open_console(&mut self) {
        if self.console_open() {
            return;
        }
        let already_frozen = self.bug_open();
        let now = self.now;
        let screen_open = self.features.layer_open;
        let state = self.features.console_mut();
        state.open = true;
        if !already_frozen {
            state.freeze(now, screen_open);
        }
        self.show_screen();
        self.focus_console_input();
    }

    /// Closes the debug console overlay and unfreezes the table if the console froze it.
    pub(super) fn close_console(&mut self) {
        if !self.console_open() {
            return;
        }
        let now = self.now;
        let state = self.features.console_mut();
        state.open = false;
        state.unfreeze(now);
        self.layer.focus(None);
        self.show_screen();
    }

    /// Handles `Input::ConsoleReply` from `ConsoleService`.
    pub(super) fn take_console_reply(&mut self, reply: Reply) {
        self.features.console_mut().push_reply(reply);
        if self.console_open() {
            self.show_screen();
            self.scroll_console_to_bottom();
        }
    }

    /// Loads saved history text (`console_history.txt`) from the host.
    pub(super) fn take_console_history(&mut self, text: &str) {
        let mut history = History::default();
        history.load_from_str(text);
        let state = self.features.console_mut();
        *state.editor.history_mut() = history;
    }

    /// Updates the cached save file list used for `resume <save>` completion.
    pub(super) fn take_console_saves(&mut self, saves: Vec<String>) {
        self.features.console_mut().saves = saves;
    }

    /// Sets an optional suggested command shown as ghost text when the console is empty.
    pub(super) fn take_console_suggestion(&mut self, suggestion: Option<String>) {
        self.features.console_mut().suggestion = suggestion;
        if self.console_open() {
            self.show_screen();
        }
    }

    /// Starts the client in recovery mode on the Start screen in safe mode (Baseline tier,
    /// reduced motion), populates the console with `banner` lines and `suggestion` as ghost text,
    /// and opens the console so it is visible on the first drawn frame.
    pub fn enter_recovery(&mut self, banner: Vec<Line>, suggestion: Option<String>) {
        let state = self.features.console_mut();
        state.in_recovery = true;
        for line in banner {
            state.push_line(line);
        }
        state.suggestion = suggestion;
        self.apply_motion();
        self.set_tier(kit_ui::input::Tier::Baseline);
        self.open_console();
    }

    /// Clears recovery safe mode and any recovery ghost suggestion without changing whether the
    /// console is open (used when a game starts or resumes).
    pub(super) fn clear_recovery_state(&mut self) {
        let state = self.features.console_mut();
        if !state.in_recovery && state.suggestion.is_none() {
            return;
        }
        state.in_recovery = false;
        state.suggestion = None;
        self.apply_motion();
    }

    /// Leaves recovery mode: clears any recovery ghost suggestion, restores normal motion, and
    /// closes the console if open.
    pub(super) fn leave_recovery(&mut self) {
        self.clear_recovery_state();
        self.close_console();
    }

    /// Catches the `console` key (Backquote / `` ` `` / `~`) before `nav_input.rs` or any focused
    /// field sees it, and takes all keyboard input while the console is open.
    pub(super) fn console_key(&mut self, key: Key) -> bool {
        if self.console_open() {
            return self.handle_open_console_key(key);
        }
        if self.capturing_input() {
            return false;
        }
        match self.feature_shortcut(CONSOLE, key) {
            Some(KeyResponse::Action(_)) => {
                self.features.console_mut().suppress_backquote_text = true;
                self.open_console();
                true
            }
            Some(KeyResponse::Handled) => true,
            None => false,
        }
    }

    /// Catches typed `` ` `` or `~` before any focused text field sees it, and routes all text
    /// and paste input to `LineEditor` while the console is open.
    pub(super) fn console_text(&mut self, event: &DeviceInput) -> bool {
        if let DeviceInput::Text(TextChange::Replace(words)) = event {
            if !self.console_open() {
                return false;
            }
            self.features.console_mut().editor.replace_text(words);
            self.show_screen();
            return true;
        }
        if let DeviceInput::Text(TextChange::Insert(words)) = event {
            if self.features.console().suppress_backquote_text && (words == "`" || words == "~") {
                self.features.console_mut().suppress_backquote_text = false;
                return true;
            }
            self.features.console_mut().suppress_backquote_text = false;
            if !self.console_open() {
                if words == "`" || words == "~" {
                    self.open_console();
                    return true;
                }
                return false;
            }
            let chars: Vec<char> = words.chars().collect();
            for ch in chars {
                let action = self.feed_console_key(ConsoleKey::Char(ch));
                self.apply_editor_action(action);
                if !self.console_open() {
                    return true;
                }
            }
            self.show_screen();
            return true;
        }
        if !self.console_open() {
            return false;
        }
        if let DeviceInput::Paste(words) = event {
            self.features.console_mut().editor.paste(words);
            self.show_screen();
        }
        true
    }

    /// Handles pointer input while the console is open: scrollback wheel and clicks inside the
    /// console work; pointer input outside the console does nothing.
    pub(super) fn console_point(&mut self, point: &ScenePoint) {
        let pointer = point.pointer;
        if pointer.phase == PointerPhase::Wheel {
            let _ = self.scroll_pointer(point);
            return;
        }
        if let Some(flat) = &point.flat
            && let Some((action, _)) = &flat.press
            && action.downcast_ref::<Message>().is_some()
        {
            if pointer.phase == PointerPhase::Up && pointer.button == Button::Primary {
                let action = action.clone();
                self.dispatch(&action);
            }
            return;
        }
        // A click in the input line moves the caret there; clicks outside do nothing.
        if pointer.phase == PointerPhase::Down
            && pointer.button == Button::Primary
            && let Some(flat) = &point.flat
            && flat.role == Role::Field
        {
            self.focus_console_input();
            self.layer.press_field(self.now, pointer.position, false);
            let at = self.layer.field(CONSOLE_INPUT_FIELD).caret as usize;
            self.features.console_mut().editor.set_cursor(at);
            self.show_screen();
        }
    }

    /// Handles requests emitted by the console feature's `Feature::update`.
    pub(super) fn console_request(&mut self, request: ConsoleRequest) -> bool {
        match request {
            ConsoleRequest::Open => self.open_console(),
            ConsoleRequest::PickCompletion(index) => self.pick_console_completion(index),
            ConsoleRequest::ToggleTall => {
                let tall = !self.console_tall();
                self.set_console_tall(tall);
            }
        }
        true
    }

    /// Composes the console overlay above `under` when open.
    pub(super) fn compose_console(&self, under: Option<Element>) -> Option<Element> {
        if !self.console_open() {
            return under;
        }
        let registry = self.console_registry();
        let completer = Completer::new(&registry);
        let ctx = self.console_completion_context();
        let state = self.features.console();
        let input_spans = highlight(&registry, state.editor.buffer(), &ctx);
        let ghost = self.console_ghost();
        let placeholder = self.words.format(&Msg::screen_console_placeholder());
        let reverse_search_prefix = state.editor.reverse_search().map(|rs| {
            self.words
                .format(&Msg::screen_console_reverse_search(rs.query.clone()))
        });
        let compact = matches!(self.show.table().profile().size_class(), SizeClass::Compact);
        // A phone has no Tab key, so it shows the candidates as a strip of buttons to tap before
        // any is chosen. The desktop lists them only once Tab has put the first in the line.
        let live_menu = if compact
            && state.editor.completion_menu().is_none()
            && state.editor.reverse_search().is_none()
        {
            let set = completer.complete(state.editor.buffer(), state.editor.cursor(), &ctx);
            (!set.items.is_empty()).then(|| vellum_console::CompletionMenu {
                replace_start: set.replace.start,
                current_len: set.replace.len(),
                items: set.items,
                selected: None,
            })
        } else {
            None
        };
        let overlay = view::overlay(
            state,
            &view::ViewInput {
                window: self.window,
                compact,
                tall: state.tall,
                size_label: self.words.format(&if state.tall {
                    Msg::screen_console_shrink()
                } else {
                    Msg::screen_console_expand()
                }),
                placeholder,
                reverse_search_prefix,
                input_spans,
                ghost,
                completion: if compact {
                    state.editor.completion_menu().or(live_menu.as_ref())
                } else {
                    state.editor.completion_menu()
                },
            },
        );
        Some(view::compose(under, overlay))
    }

    fn handle_open_console_key(&mut self, key: Key) -> bool {
        if key.phase == KeyPhase::Up {
            return true;
        }
        let command = if self.mac() {
            key.modifiers.command && !key.modifiers.control
        } else {
            key.modifiers.control && !key.modifiers.command
        };
        match key.code {
            KeyCode::ArrowUp | KeyCode::ArrowDown
                if command && !key.modifiers.alt && !key.modifiers.shift =>
            {
                self.set_console_tall(key.code == KeyCode::ArrowUp);
                return true;
            }
            KeyCode::PageUp | KeyCode::PageDown => {
                let step = self.data().pointer.scroll.key_step_points;
                self.layer.scroll_named_by(CONSOLE_SCROLLBACK, key, step);
                return true;
            }
            KeyCode::Backquote
                if !key.modifiers.control && !key.modifiers.alt && !key.modifiers.command =>
            {
                let empty = self.features.console().editor.buffer().is_empty()
                    && self.features.console().editor.reverse_search().is_none();
                if empty {
                    self.features.console_mut().suppress_backquote_text = true;
                    self.close_console();
                }
                // When non-empty, let the paired `DeviceInput::Text` insert `` ` `` or `~`.
                return true;
            }
            _ => {}
        }
        if let Some(console_key) = translate_key(key, self.mac()) {
            let action = self.feed_console_key(console_key);
            self.apply_editor_action(action);
            if self.console_open() {
                self.show_screen();
                self.sync_console_text_entry();
            }
        }
        true
    }

    fn feed_console_key(&mut self, key: ConsoleKey) -> EditorAction {
        let registry = self.console_registry();
        let completer = Completer::new(&registry);
        let view = self.show.latest().map(|u| u.view.clone());
        let recordings = self.features.testing_recordings().to_vec();
        let saves = self.features.console().saves.clone();
        let ctx = ClientCompletionContext {
            view: view.as_ref(),
            recordings: &recordings,
            saves: &saves,
        };
        self.features
            .console_mut()
            .editor
            .handle_key(key, &completer, &ctx)
    }

    fn apply_editor_action(&mut self, action: EditorAction) {
        match action {
            EditorAction::None => {}
            EditorAction::ClearScrollback => {
                self.features.console_mut().scrollback.clear();
            }
            EditorAction::Close => {
                self.close_console();
            }
            EditorAction::RequestPaste => {
                self.requests.push_back(Request::Paste);
            }
            EditorAction::Submit(line) => {
                self.submit_console_line(line);
            }
        }
    }

    fn submit_console_line(&mut self, line: String) {
        let registry = self.console_registry();
        let ctx = self.console_completion_context();
        let mut echoed = vec![Span::new(TokenClass::Flag, "> ")];
        echoed.extend(highlight(&registry, &line, &ctx));
        let history_text = self.features.console().editor.history().to_file_string();
        self.features
            .console_mut()
            .push_line(Line::from_spans(echoed));
        self.requests
            .push_back(Request::ConsoleSaveHistory(history_text));

        if line.trim().eq_ignore_ascii_case("history") {
            let entries: Vec<Line> = self
                .features
                .console()
                .editor
                .history()
                .entries()
                .iter()
                .enumerate()
                .map(|(idx, entry)| {
                    Line::from_spans(vec![
                        Span::new(TokenClass::Number, format!("{:>4}  ", idx + 1)),
                        Span::plain(entry.as_str()),
                    ])
                })
                .collect();
            self.features.console_mut().push_reply(Reply::ok(entries));
            self.scroll_console_to_bottom();
            return;
        }

        self.requests.push_back(Request::ConsoleRun(line));
        self.scroll_console_to_bottom();
    }

    fn pick_console_completion(&mut self, index: usize) {
        let registry = self.console_registry();
        let completer = Completer::new(&registry);
        let view = self.show.latest().map(|u| u.view.clone());
        let recordings = self.features.testing_recordings().to_vec();
        let saves = self.features.console().saves.clone();
        let ctx = ClientCompletionContext {
            view: view.as_ref(),
            recordings: &recordings,
            saves: &saves,
        };
        if self
            .features
            .console_mut()
            .editor
            .pick_completion(&completer, &ctx, index)
        {
            self.show_screen();
            self.sync_console_text_entry();
        }
    }

    fn sync_console_text_entry(&mut self) {
        if let Some(entry) = self.layer.text_entry() {
            self.requests.push_back(Request::BeginTextEntry {
                field: entry.field,
                rect: entry.rect,
                multiline: entry.multiline,
                font_size: entry.font_size,
                text: self.console_buffer().to_owned(),
            });
        }
    }

    fn set_console_tall(&mut self, tall: bool) {
        if self.console_tall() == tall {
            return;
        }
        self.features.console_mut().tall = tall;
        self.features.console_mut().scroll_to_bottom = true;
        self.show_screen();
        self.scroll_console_to_bottom();
    }

    fn focus_console_input(&mut self) {
        self.layer.focus_field(CONSOLE_INPUT_FIELD);
    }

    fn scroll_console_to_bottom(&mut self) {
        if self.features.console().scroll_to_bottom {
            self.layer.scroll_to_end(CONSOLE_SCROLLBACK);
            self.features.console_mut().scroll_to_bottom = false;
        }
    }

    fn console_registry(&self) -> Registry<()> {
        let include_tools =
            cfg!(feature = "stories") || !self.features.testing_recordings().is_empty();
        Registry::with_defaults(include_tools)
    }

    fn console_completion_context(&self) -> ClientCompletionContext<'_> {
        ClientCompletionContext {
            view: self.show.latest().map(|u| &u.view),
            recordings: self.features.testing_recordings(),
            saves: &self.features.console().saves,
        }
    }
}

fn translate_key(key: Key, mac: bool) -> Option<ConsoleKey> {
    let m = key.modifiers;
    if m.control && !m.alt && !m.command {
        return match key.code {
            KeyCode::A => Some(ConsoleKey::CtrlA),
            KeyCode::E => Some(ConsoleKey::CtrlE),
            KeyCode::W => Some(ConsoleKey::CtrlW),
            KeyCode::U => Some(ConsoleKey::CtrlU),
            KeyCode::K => Some(ConsoleKey::CtrlK),
            KeyCode::Y => Some(ConsoleKey::CtrlY),
            KeyCode::C => Some(ConsoleKey::CtrlC),
            KeyCode::L => Some(ConsoleKey::CtrlL),
            KeyCode::R => Some(ConsoleKey::CtrlR),
            KeyCode::V => Some(ConsoleKey::CtrlV),
            _ => None,
        };
    }
    if m.alt && !m.control && !m.command {
        return match key.code {
            KeyCode::ArrowLeft => Some(ConsoleKey::AltLeft),
            KeyCode::ArrowRight => Some(ConsoleKey::AltRight),
            KeyCode::B => Some(ConsoleKey::AltB),
            KeyCode::F => Some(ConsoleKey::AltF),
            KeyCode::Backspace => Some(ConsoleKey::AltBackspace),
            _ => None,
        };
    }
    if mac && m.command && !m.control && !m.alt {
        return match key.code {
            KeyCode::ArrowLeft => Some(ConsoleKey::CmdLeft),
            KeyCode::ArrowRight => Some(ConsoleKey::CmdRight),
            KeyCode::V => Some(ConsoleKey::CmdV),
            _ => None,
        };
    }
    if m.control || m.alt || m.command {
        return None;
    }
    match key.code {
        KeyCode::ArrowLeft => Some(ConsoleKey::Left),
        KeyCode::ArrowRight => Some(ConsoleKey::Right),
        KeyCode::ArrowUp => Some(ConsoleKey::Up),
        KeyCode::ArrowDown => Some(ConsoleKey::Down),
        KeyCode::Home => Some(ConsoleKey::Home),
        KeyCode::End => Some(ConsoleKey::End),
        KeyCode::Backspace => Some(ConsoleKey::Backspace),
        KeyCode::Delete => Some(ConsoleKey::Delete),
        KeyCode::Tab if m.shift => Some(ConsoleKey::BackTab),
        KeyCode::Tab => Some(ConsoleKey::Tab),
        KeyCode::Enter => Some(ConsoleKey::Enter),
        KeyCode::Escape => Some(ConsoleKey::Escape),
        _ => None,
    }
}
