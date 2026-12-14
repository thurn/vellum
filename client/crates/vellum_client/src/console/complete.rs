//! Console completion context backed by the current `PlayerView`, hidden zones, replay
//! checkpoints, save files, and the card store.

use std::collections::HashSet;

use vellum_console::{CheckpointItem, CheckpointKind, CompletionContext, ObjectSummary};
use vellum_engine::ids::SlotId;
use vellum_engine::{GameTable, Layout, State, Zone, ZoneKey};
use vellum_session::Game;
use vellum_session::protocol::{ObjectId, PlayerView, ZoneName};
use vellum_session::replay::ReplayFile;

/// Lightweight [`CompletionContext`] wrapping only a [`PlayerView`] (for candidate labels).
pub(super) struct ViewOnlyContext<'a>(pub &'a PlayerView);

impl CompletionContext for ViewOnlyContext<'_> {
    fn view(&self) -> Option<&PlayerView> {
        Some(self.0)
    }
}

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

/// Collects objects from `state` in hidden zones (library, opponent hands, sideboard, face-down
/// cards) that do not appear with a visible name in `view`.
pub(super) fn collect_hidden_objects<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    view: &PlayerView,
) -> Vec<ObjectSummary> {
    let mut seen: HashSet<ObjectId> = view
        .objects
        .iter()
        .filter(|obj| obj.name.is_some())
        .map(|obj| obj.slot)
        .collect();
    let mut out = Vec::new();

    let mut push_slot = |slot: L::Slot, zone: Zone| {
        let id = ObjectId(slot.num());
        if seen.insert(id) {
            out.push(ObjectSummary {
                slot: id,
                name: state.definition_name(table, slot).to_owned(),
                zone: to_zone_name(zone),
                triggered: false,
            });
        }
    };

    for &slot in state.battlefield() {
        push_slot(slot, Zone::Battlefield);
    }
    let players: Vec<_> = (0..8u8)
        .filter_map(vellum_engine::Seat::try_new)
        .filter(|&s| state.players().contains(s))
        .collect();
    for player in players {
        for &slot in state.library(player).iter().rev() {
            push_slot(slot, Zone::Library);
        }
        for slot in state.zone(ZoneKey::Of(player, Zone::Hand)).sorted(|s| s) {
            push_slot(slot, Zone::Hand);
        }
        for &slot in state.graveyard(player).iter().rev() {
            push_slot(slot, Zone::Graveyard);
        }
        for slot in state.zone(ZoneKey::Of(player, Zone::Exile)).sorted(|s| s) {
            push_slot(slot, Zone::Exile);
        }
    }

    out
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

fn to_zone_name(zone: Zone) -> ZoneName {
    match zone {
        Zone::Battlefield => ZoneName::Battlefield,
        Zone::Command => ZoneName::Command,
        Zone::Exile | Zone::Nowhere | Zone::Merged => ZoneName::Exile,
        Zone::Graveyard => ZoneName::Graveyard,
        Zone::Hand => ZoneName::Hand,
        Zone::Library => ZoneName::Library,
        Zone::Stack => ZoneName::Stack,
    }
}
