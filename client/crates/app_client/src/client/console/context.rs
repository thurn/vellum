//! `CompletionContext` backed by the client's current view, faces, recordings, and saves.

use std::collections::BTreeSet;

use vellum_console::{CheckpointItem, CheckpointKind, CompletionContext, Item, quote_if_needed};
use vellum_protocol::PlayerView;

/// Completion context for the in-client debug console overlay.
pub(super) struct ClientCompletionContext<'a> {
    pub view: Option<&'a PlayerView>,
    pub recordings: &'a [String],
    pub saves: &'a [String],
}

impl CompletionContext for ClientCompletionContext<'_> {
    fn view(&self) -> Option<&PlayerView> {
        self.view
    }

    fn card_names(&self, prefix: &str) -> Vec<String> {
        let mut names = BTreeSet::new();
        if let Some(view) = self.view {
            for obj in &view.objects {
                if let Some(name) = &obj.name
                    && !name.is_empty()
                    && starts_with_ci(name, prefix)
                {
                    names.insert(name.clone());
                }
            }
        }
        names.into_iter().collect()
    }

    fn save_files(&self) -> Vec<String> {
        self.saves.to_vec()
    }

    fn checkpoints(&self) -> Vec<CheckpointItem> {
        let mut items = Vec::new();
        if let Some(view) = self.view {
            let turn = u32::from(view.turn.number).max(1);
            for t in (1..=turn).rev() {
                items.push(CheckpointItem {
                    kind: CheckpointKind::Turn,
                    index: t,
                    detail: format!("turn {t}"),
                });
            }
            let decision_count = match &view.status {
                vellum_protocol::protocol::Status::Deciding { decision } => decision.id.seq.min(20),
                _ => 0,
            };
            for d in (0..=decision_count).rev() {
                items.push(CheckpointItem {
                    kind: CheckpointKind::Decision,
                    index: d,
                    detail: format!("decision {d}"),
                });
            }
        }
        items
    }

    fn text_suggestions(&self, command: &str, _arg_name: &str, prefix: &str) -> Vec<Item> {
        match command {
            "find" => self
                .card_names(prefix)
                .into_iter()
                .map(|name| Item::new(quote_if_needed(&name), "card"))
                .collect(),
            "fixture" => self
                .recordings
                .iter()
                .filter(|name| starts_with_ci(name, prefix))
                .map(|name| Item::new(quote_if_needed(name), "recording"))
                .collect(),
            "do" => ["press", "hover", "key", "still"]
                .into_iter()
                .filter(|verb| starts_with_ci(verb, prefix))
                .map(|verb| Item::new(verb, "action"))
                .collect(),
            "save export" => ["save.json"]
                .into_iter()
                .filter(|path| starts_with_ci(path, prefix))
                .map(|path| Item::new(path, "path"))
                .collect(),
            "report" => ["\"stuck prompt\"", "\"AI timeout\""]
                .into_iter()
                .filter(|text| starts_with_ci(text, prefix))
                .map(|text| Item::new(text, "note"))
                .collect(),
            _ => Vec::new(),
        }
    }
}

fn starts_with_ci(haystack: &str, prefix: &str) -> bool {
    haystack.len() >= prefix.len()
        && haystack.is_char_boundary(prefix.len())
        && haystack[..prefix.len()].eq_ignore_ascii_case(prefix)
}
