//! Console completion context backed by the current `PlayerView`, hidden zones, replay
//! checkpoints, save files, and the card store.

use vellum_console::{CheckpointItem, CheckpointKind, CompletionContext, ObjectSummary};
use vellum_session::Game;
use vellum_session::console::collect_hidden_objects;
use vellum_session::protocol::PlayerView;
use vellum_session::replay::ReplayFile;

/// Snapshot of game, replay, and save state used for console tab completion.
#[derive(Default)]
pub(super) struct ConsoleCompletionContext {
    pub view: Option<PlayerView>,
    pub hidden: Vec<ObjectSummary>,
    pub checkpoints: Vec<CheckpointItem>,
    pub saves: Vec<String>,
}

impl ConsoleCompletionContext {
    /// Builds a completion snapshot from a live or offline [`Game`] and available save names.
    pub(super) fn from_game(game: &mut Game, saves: Vec<String>) -> Self {
        let view = game.view();
        let hidden = if let Some(state) = game.large() {
            collect_hidden_objects(state, game.table(), &view)
        } else {
            collect_hidden_objects(game.state(), game.table(), &view)
        };
        let checkpoints = checkpoints_from_replay(game.replay());
        Self {
            view: Some(view),
            hidden,
            checkpoints,
            saves,
        }
    }
}

impl CompletionContext for ConsoleCompletionContext {
    fn view(&self) -> Option<&PlayerView> {
        self.view.as_ref()
    }

    fn hidden_objects(&self) -> Vec<ObjectSummary> {
        self.hidden.clone()
    }

    fn card_names(&self, prefix: &str) -> Vec<String> {
        let lower = prefix.to_ascii_lowercase();
        let mut out = Vec::new();
        for card in vellum_cards::CARDS.cards() {
            if lower.is_empty() || card.name.to_ascii_lowercase().starts_with(&lower) {
                out.push(card.name.to_owned());
                if out.len() >= 50 {
                    break;
                }
            }
        }
        out
    }

    fn save_files(&self) -> Vec<String> {
        self.saves.clone()
    }

    fn checkpoints(&self) -> Vec<CheckpointItem> {
        self.checkpoints.clone()
    }
}

fn checkpoints_from_replay(replay: &ReplayFile) -> Vec<CheckpointItem> {
    let mut items = Vec::new();
    let decisions = replay.human_answer_count();
    for i in 1..=decisions {
        items.push(CheckpointItem {
            kind: CheckpointKind::Decision,
            index: i as u32,
            detail: format!("rewind {i} decision(s)"),
        });
    }
    for turn in replay.turn_checkpoints() {
        items.push(CheckpointItem {
            kind: CheckpointKind::Turn,
            index: u32::from(turn),
            detail: format!("start of turn {turn}"),
        });
    }
    items
}
