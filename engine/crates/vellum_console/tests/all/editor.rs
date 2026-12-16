//! `LineEditor` tests covering every key binding, ghost text precedence, Tab cycling,
//! prefix history search, Ctrl+R incremental reverse search, deduplication, space-prefixed
//! unsaved lines, `;`, and `!!`.

use vellum_console::{Completer, EditorAction, History, Key, LineEditor, Registry};

use crate::FakeContext;

fn type_str<C>(
    editor: &mut LineEditor,
    text: &str,
    completer: &Completer<'_, C>,
    ctx: &FakeContext,
) {
    for ch in text.chars() {
        let action = editor.handle_key(Key::Char(ch), completer, ctx);
        assert_eq!(action, EditorAction::None);
    }
}

#[test]
fn tab_cycles_candidates_in_place_forward_and_back() {
    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();

    // `r` matches several verbs. The first Tab puts the first one in the buffer at once, with no
    // step that only inserts their common prefix.
    type_str(&mut editor, "r", &completer, &ctx);
    editor.handle_key(Key::Tab, &completer, &ctx);
    let menu = editor.completion_menu().expect("a cycle is under way");
    assert_eq!(menu.selected, Some(0));
    let first_item = menu.items[0].text.clone();
    let second_item = menu.items[1].text.clone();
    let last_item = menu.items.last().unwrap().text.clone();
    assert_eq!(editor.buffer(), first_item);
    assert_eq!(editor.cursor(), first_item.len());
    assert_eq!(
        editor.ghost_text(&completer, &ctx),
        None,
        "no ghost text while cycling"
    );

    // Repeated Tab cycles forward to item 1.
    editor.handle_key(Key::Tab, &completer, &ctx);
    assert_eq!(editor.buffer(), second_item);
    assert_eq!(editor.completion_menu().unwrap().selected, Some(1));

    // Shift+Tab cycles backward to item 0, then wraps to last item.
    editor.handle_key(Key::BackTab, &completer, &ctx);
    assert_eq!(editor.buffer(), first_item);
    editor.handle_key(Key::BackTab, &completer, &ctx);
    assert_eq!(editor.buffer(), last_item);

    // Typing ends the cycle and keeps the chosen word.
    editor.handle_key(Key::Char(' '), &completer, &ctx);
    assert!(editor.completion_menu().is_none());
    assert_eq!(editor.buffer(), format!("{last_item} "));
}

#[test]
fn mistyped_history_lines_are_not_suggested() {
    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut history = History::default();
    history.push("ddfgfdg");
    let mut editor = LineEditor::with_history(history);

    // `d` suggests the `do` command from the grammar, never the unknown history line.
    type_str(&mut editor, "d", &completer, &ctx);
    let ghost = editor.ghost_text(&completer, &ctx).unwrap_or_default();
    assert!(
        !ghost.starts_with("dfg"),
        "unknown history line suggested: {ghost:?}"
    );

    // Up still recalls it, as zsh does.
    editor.handle_key(Key::CtrlC, &completer, &ctx);
    editor.handle_key(Key::Up, &completer, &ctx);
    assert_eq!(editor.buffer(), "ddfgfdg");
}

#[test]
fn set_cursor_clamps_to_a_character_boundary() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();
    type_str(&mut editor, "find é", &completer, &ctx);
    editor.set_cursor(6);
    assert_eq!(editor.cursor(), 5, "inside `é` moves to its start");
    editor.set_cursor(99);
    assert_eq!(editor.cursor(), editor.buffer().len());
}

#[test]
fn history_ghost_text_wins_over_grammar_ghost_text_and_accept_keys() {
    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut history = History::default();
    history.push("exile @3 --with-rules");
    let mut editor = LineEditor::with_history(history);

    // Grammar would complete `ex` -> `exile`, but history has `exile @3 --with-rules`.
    type_str(&mut editor, "ex", &completer, &ctx);
    assert_eq!(
        editor.ghost_text(&completer, &ctx).as_deref(),
        Some("ile @3 --with-rules")
    );

    // Alt+Right at end of line accepts the next word of ghost text.
    editor.handle_key(Key::AltRight, &completer, &ctx);
    assert_eq!(editor.buffer(), "exile");

    // Right arrow at end of line accepts the rest of ghost text.
    editor.handle_key(Key::Right, &completer, &ctx);
    assert_eq!(editor.buffer(), "exile @3 --with-rules");

    // Clear and test End accepting grammar ghost text when no history matches.
    editor.handle_key(Key::CtrlC, &completer, &ctx);
    type_str(&mut editor, "conced", &completer, &ctx);
    assert_eq!(editor.ghost_text(&completer, &ctx).as_deref(), Some("e"));
    editor.handle_key(Key::End, &completer, &ctx);
    assert_eq!(editor.buffer(), "concede");
}

#[test]
fn prefix_history_search_up_and_down_preserves_prefix_and_cursor() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut history = History::default();
    history.push("life you 10");
    history.push("status");
    history.push("life opponent 5");
    let mut editor = LineEditor::with_history(history);

    // Empty line walks all history newest first.
    editor.handle_key(Key::Up, &completer, &ctx);
    assert_eq!(editor.buffer(), "life opponent 5");
    editor.handle_key(Key::Up, &completer, &ctx);
    assert_eq!(editor.buffer(), "status");
    editor.handle_key(Key::Down, &completer, &ctx);
    assert_eq!(editor.buffer(), "life opponent 5");
    editor.handle_key(Key::Down, &completer, &ctx);
    assert_eq!(editor.buffer(), "");

    // With prefix typed, Up/Down walk only matching lines, keeping cursor at prefix end.
    type_str(&mut editor, "life ", &completer, &ctx);
    assert_eq!(editor.cursor(), 5);
    editor.handle_key(Key::Up, &completer, &ctx);
    assert_eq!(editor.buffer(), "life opponent 5");
    assert_eq!(editor.cursor(), 5);
    editor.handle_key(Key::Up, &completer, &ctx);
    assert_eq!(editor.buffer(), "life you 10");
    assert_eq!(editor.cursor(), 5);
    editor.handle_key(Key::Down, &completer, &ctx);
    assert_eq!(editor.buffer(), "life opponent 5");
    editor.handle_key(Key::Down, &completer, &ctx);
    assert_eq!(editor.buffer(), "life ");
    assert_eq!(editor.cursor(), 5);
}

#[test]
fn ctrl_r_incremental_reverse_search() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut history = History::default();
    history.push("tap Island#1");
    history.push("status");
    history.push("untap Island#2");
    let mut editor = LineEditor::with_history(history);

    editor.handle_key(Key::CtrlR, &completer, &ctx);
    assert!(editor.reverse_search().is_some());

    type_str(&mut editor, "island", &completer, &ctx);
    assert_eq!(editor.buffer(), "untap Island#2");

    // Repeated Ctrl+R steps to the next older match.
    editor.handle_key(Key::CtrlR, &completer, &ctx);
    assert_eq!(editor.buffer(), "tap Island#1");

    // Escape cancels and restores pre-search buffer.
    editor.handle_key(Key::Escape, &completer, &ctx);
    assert!(editor.reverse_search().is_none());
    assert_eq!(editor.buffer(), "");

    // Ctrl+R + Enter submits the matched line.
    editor.handle_key(Key::CtrlR, &completer, &ctx);
    type_str(&mut editor, "stat", &completer, &ctx);
    let action = editor.handle_key(Key::Enter, &completer, &ctx);
    assert_eq!(action, EditorAction::Submit("status".to_owned()));
}

#[test]
fn word_motions_kill_yank_and_editing_keys() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();

    type_str(&mut editor, "move Island graveyard", &completer, &ctx);

    // Home / Ctrl+A / Cmd+Left and End / Ctrl+E / Cmd+Right
    editor.handle_key(Key::Home, &completer, &ctx);
    assert_eq!(editor.cursor(), 0);
    editor.handle_key(Key::CtrlE, &completer, &ctx);
    assert_eq!(editor.cursor(), editor.buffer().len());
    editor.handle_key(Key::CmdLeft, &completer, &ctx);
    assert_eq!(editor.cursor(), 0);
    editor.handle_key(Key::CmdRight, &completer, &ctx);
    assert_eq!(editor.cursor(), editor.buffer().len());
    editor.handle_key(Key::CtrlA, &completer, &ctx);
    assert_eq!(editor.cursor(), 0);

    // Alt+F / Alt+Right / Alt+B / Alt+Left word motions
    editor.handle_key(Key::AltF, &completer, &ctx);
    assert_eq!(editor.cursor(), 4); // after "move"
    editor.handle_key(Key::AltRight, &completer, &ctx);
    assert_eq!(editor.cursor(), 11); // after "Island"
    editor.handle_key(Key::AltB, &completer, &ctx);
    assert_eq!(editor.cursor(), 5); // start of "Island"
    editor.handle_key(Key::AltLeft, &completer, &ctx);
    assert_eq!(editor.cursor(), 0);

    // Delete and Backspace
    editor.handle_key(Key::Delete, &completer, &ctx);
    assert_eq!(editor.buffer(), "ove Island graveyard");
    editor.handle_key(Key::Char('m'), &completer, &ctx);
    assert_eq!(editor.buffer(), "move Island graveyard");
    editor.handle_key(Key::Backspace, &completer, &ctx);
    editor.handle_key(Key::Char('m'), &completer, &ctx);

    // Ctrl+K kills to end, Ctrl+Y yanks it back
    editor.handle_key(Key::CtrlE, &completer, &ctx);
    editor.handle_key(Key::AltLeft, &completer, &ctx);
    editor.handle_key(Key::CtrlK, &completer, &ctx);
    assert_eq!(editor.buffer(), "move Island ");
    assert_eq!(editor.kill_buffer(), "graveyard");
    editor.handle_key(Key::CtrlY, &completer, &ctx);
    assert_eq!(editor.buffer(), "move Island graveyard");

    // Ctrl+W / Alt+Backspace kills word before cursor
    editor.handle_key(Key::CtrlW, &completer, &ctx);
    assert_eq!(editor.buffer(), "move Island ");
    assert_eq!(editor.kill_buffer(), "graveyard");
    editor.handle_key(Key::AltBackspace, &completer, &ctx);
    assert_eq!(editor.buffer(), "move ");

    // Ctrl+U kills to start
    editor.handle_key(Key::CtrlU, &completer, &ctx);
    assert_eq!(editor.buffer(), "");
    assert_eq!(editor.kill_buffer(), "move ");

    // Paste & RequestPaste
    assert_eq!(
        editor.handle_key(Key::CmdV, &completer, &ctx),
        EditorAction::RequestPaste
    );
    assert_eq!(
        editor.handle_key(Key::CtrlV, &completer, &ctx),
        EditorAction::RequestPaste
    );
    editor.handle_key(Key::Paste("tap @1\npass".to_owned()), &completer, &ctx);
    assert_eq!(editor.buffer(), "tap @1 pass");

    // Ctrl+L clears scrollback, Ctrl+C clears line
    assert_eq!(
        editor.handle_key(Key::CtrlL, &completer, &ctx),
        EditorAction::ClearScrollback
    );
    editor.handle_key(Key::CtrlC, &completer, &ctx);
    assert_eq!(editor.buffer(), "");
}

#[test]
fn close_keys_backtick_tilde_and_escape() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();

    // On an empty line, Escape, `, and ~ close the console.
    assert_eq!(
        editor.handle_key(Key::Escape, &completer, &ctx),
        EditorAction::Close
    );
    assert_eq!(
        editor.handle_key(Key::Char('`'), &completer, &ctx),
        EditorAction::Close
    );
    assert_eq!(
        editor.handle_key(Key::Char('~'), &completer, &ctx),
        EditorAction::Close
    );

    // With text typed, ` and ~ are inserted into the buffer.
    type_str(&mut editor, "find ", &completer, &ctx);
    assert_eq!(
        editor.handle_key(Key::Char('`'), &completer, &ctx),
        EditorAction::None
    );
    assert_eq!(
        editor.handle_key(Key::Char('~'), &completer, &ctx),
        EditorAction::None
    );
    assert_eq!(editor.buffer(), "find `~");
}

#[test]
fn history_dedup_space_prefixed_unsaved_semicolon_and_bang_bang() {
    let reg = Registry::<()>::with_defaults(false);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();

    type_str(&mut editor, "status", &completer, &ctx);
    assert_eq!(
        editor.handle_key(Key::Enter, &completer, &ctx),
        EditorAction::Submit("status".to_owned())
    );

    type_str(&mut editor, "tap @1; pass", &completer, &ctx);
    assert_eq!(
        editor.handle_key(Key::Enter, &completer, &ctx),
        EditorAction::Submit("tap @1; pass".to_owned())
    );

    // Duplicate moves to newest position instead of appearing twice.
    type_str(&mut editor, "status", &completer, &ctx);
    editor.handle_key(Key::Enter, &completer, &ctx);
    assert_eq!(
        editor.history().entries(),
        &["tap @1; pass".to_owned(), "status".to_owned()]
    );

    // Space-prefixed line is submitted but NOT saved in history.
    type_str(&mut editor, " secret", &completer, &ctx);
    assert_eq!(
        editor.handle_key(Key::Enter, &completer, &ctx),
        EditorAction::Submit(" secret".to_owned())
    );
    assert_eq!(
        editor.history().entries(),
        &["tap @1; pass".to_owned(), "status".to_owned()]
    );

    // `!!` expands to the last saved command (`status`).
    type_str(&mut editor, "!!", &completer, &ctx);
    assert_eq!(
        editor.handle_key(Key::Enter, &completer, &ctx),
        EditorAction::Submit("status".to_owned())
    );
}

#[test]
fn line_editor_caps_buffer_at_64kib() {
    use vellum_console::MAX_COMMAND_BYTES;

    let reg = Registry::<()>::with_defaults(true);
    let completer = Completer::new(&reg);
    let ctx = FakeContext::default();
    let mut editor = LineEditor::new();

    editor.paste(&"a".repeat(60_000));
    assert_eq!(editor.buffer().len(), 60_000);
    editor.paste(&"b".repeat(20_000));
    assert_eq!(editor.buffer().len(), MAX_COMMAND_BYTES);
    assert_eq!(editor.cursor(), MAX_COMMAND_BYTES);

    // Additional keystrokes at the cap are ignored rather than growing the buffer.
    editor.handle_key(Key::Char('z'), &completer, &ctx);
    assert_eq!(editor.buffer().len(), MAX_COMMAND_BYTES);

    // Multi-byte UTF-8 replacement truncates cleanly on a character boundary.
    editor.replace_text(&"é".repeat(40_000));
    assert_eq!(editor.buffer().len(), MAX_COMMAND_BYTES);
    assert_eq!(editor.cursor(), MAX_COMMAND_BYTES);

    // Killing and yanking back cannot exceed the cap.
    editor.handle_key(Key::CtrlU, &completer, &ctx);
    assert!(editor.buffer().is_empty());
    editor.paste("prefix");
    editor.handle_key(Key::CtrlY, &completer, &ctx);
    assert_eq!(editor.buffer().len(), MAX_COMMAND_BYTES);
}
