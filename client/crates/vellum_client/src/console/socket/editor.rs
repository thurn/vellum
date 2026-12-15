//! Terminal clients send one key per request. The service thread holds each terminal's
//! editor between requests, so it has the same editing and completion rules as the overlay.

use std::collections::VecDeque;
use std::sync::mpsc::channel;

use app_client::Input;
use serde_json::json;
use vellum_console::{Completer, EditorAction, History, Key, LineEditor, Registry};

use super::{Answer, ConsoleHandle};
use crate::console::{ConsoleContext, ServiceWork, completion_context};

pub(super) fn edit(console: &ConsoleHandle, request: &str) -> Answer {
    console.enable_inspect();
    let (tx, rx) = channel();
    let _ = console
        .sender
        .send(ServiceWork::Edit(request.to_owned(), tx));
    rx.recv()
        .unwrap_or_else(|_| Err("console service thread stopped".to_owned()))
}

#[derive(Default)]
pub(crate) struct Terminals(VecDeque<(u64, LineEditor)>);

impl Terminals {
    pub(crate) fn update(
        &mut self,
        request: &str,
        registry: &Registry<ConsoleContext>,
        ctx: &mut ConsoleContext,
    ) -> Answer {
        let (id, raw) = request
            .split_once(' ')
            .ok_or("edit expects a session and key")?;
        let id = id.parse::<u64>().map_err(|_| "invalid editor session")?;
        let key: String = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        let path = ctx
            .replays_dir()
            .and_then(std::path::Path::parent)
            .map(|dir| dir.join(vellum_console::HISTORY_FILE_NAME));
        let existing = self
            .0
            .iter()
            .position(|(found, _)| *found == id)
            .and_then(|pos| self.0.remove(pos));
        if key == "Disconnect" {
            return Ok(String::new());
        }
        let mut editor = if let Some((_, editor)) = existing {
            editor
        } else {
            let mut history = History::default();
            if let Some(path) = &path {
                history.load_file(path).map_err(|e| e.to_string())?;
            }
            LineEditor::with_history(history)
        };
        let completer = Completer::new(registry);
        let context = completion_context(ctx);
        let mut output = json!({});
        match editor.handle_key(terminal_key(&key)?, &completer, &context) {
            EditorAction::Submit(line) => {
                if let Some(path) = path {
                    editor
                        .history()
                        .save_file(&path)
                        .map_err(|e| e.to_string())?;
                    ctx.inbox()
                        .send(Input::ConsoleHistory(editor.history().to_file_string()));
                }
                output["submit"] = json!(line);
            }
            EditorAction::Close => return Ok(json!({"close":true}).to_string()),
            EditorAction::ClearScrollback => output["clear"] = json!(true),
            EditorAction::None | EditorAction::RequestPaste => {}
        }
        output["buffer"] = json!(editor.buffer());
        output["after"] = json!(editor.buffer()[editor.cursor()..].chars().count());
        output["ghost"] = json!(editor.ghost_text(&completer, &context));
        if let Some(search) = editor.reverse_search() {
            output["search"] = json!(search.query);
            output["match"] = json!(
                search
                    .matched_index
                    .and_then(|n| editor.history().entries().get(n))
            );
        }
        if let Some(menu) = editor.completion_menu() {
            let start = menu.selected.unwrap_or(0).saturating_sub(7);
            let items: Vec<_> = menu
                .items
                .iter()
                .enumerate()
                .skip(start)
                .take(8)
                .map(|(i, item)| {
                    if Some(i) == menu.selected {
                        format!("[{}]", item.text)
                    } else {
                        item.text.clone()
                    }
                })
                .collect();
            output["menu"] = json!(items.join("  "));
        }
        // Bound abandoned sessions when a terminal dies without sending Disconnect.
        self.0.push_front((id, editor));
        self.0.truncate(16);
        Ok(output.to_string())
    }
}

fn terminal_key(key: &str) -> Result<Key, String> {
    Ok(match key {
        "Left" => Key::Left,
        "Right" => Key::Right,
        "Up" => Key::Up,
        "Down" => Key::Down,
        "Home" => Key::Home,
        "End" => Key::End,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "Tab" => Key::Tab,
        "BackTab" => Key::BackTab,
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "CtrlA" => Key::CtrlA,
        "CtrlE" => Key::CtrlE,
        "CtrlW" => Key::CtrlW,
        "CtrlU" => Key::CtrlU,
        "CtrlK" => Key::CtrlK,
        "CtrlY" => Key::CtrlY,
        "CtrlC" => Key::CtrlC,
        "CtrlL" => Key::CtrlL,
        "CtrlR" => Key::CtrlR,
        "AltLeft" => Key::AltLeft,
        "AltRight" => Key::AltRight,
        "AltB" => Key::AltB,
        "AltF" => Key::AltF,
        "AltBackspace" => Key::AltBackspace,
        _ => {
            if let Some(text) = key.strip_prefix("Paste ") {
                return Ok(Key::Paste(text.to_owned()));
            }
            let mut chars = key.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) if !ch.is_control() => Key::Char(ch),
                _ => return Err("unknown terminal key".to_owned()),
            }
        }
    })
}
