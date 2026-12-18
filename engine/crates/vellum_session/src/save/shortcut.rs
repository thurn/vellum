//! A shortcut's run as the choice log records it ([`ShortcutEntry`]): the human started a
//! loop of their cards that the session repeated for them (`vellum_card::ShortcutDef`).

use serde::{Deserialize, Serialize};
use vellum_card::ShortcutDef;

use super::ZoneName;

/// One run of a shortcut, one entry of the choice log for the whole loop. Replay finds
/// the shortcut again by its card and pieces among those the game offers, and runs it again from
/// the same position with the same seed. The answers the session gave the human in the loop
/// are not recorded: they follow from the shortcut's definition. The agent's answers in the
/// loop's first iteration are recorded after this entry as ordinary entries.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutEntry {
    /// The seat of the human who started the run, since version 20.
    pub seat: u8,
    /// The card the loop repeats ([`ShortcutDef::card`]).
    pub card: String,
    /// The cards the shortcut needs, and the zones they must be in ([`ShortcutDef::pieces`]).
    pub pieces: Vec<(String, ZoneName)>,
    /// How many iterations the human asked for; none for a shortcut that runs until the game ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// How many whole iterations ran before the run stopped.
    pub ran: u32,
}

impl ShortcutEntry {
    /// The entry of a run of `shortcut` by the human at `seat` for `count` iterations, before any
    /// has run.
    pub fn new(seat: u8, shortcut: &ShortcutDef, count: Option<u32>) -> ShortcutEntry {
        ShortcutEntry {
            seat,
            card: shortcut.card.to_owned(),
            pieces: (shortcut.pieces.iter())
                .map(|&(card, zone)| (card.to_owned(), zone.into()))
                .collect(),
            count,
            ran: 0,
        }
    }

    /// Whether this entry records a run of `shortcut`.
    pub fn is_of(&self, shortcut: &ShortcutDef) -> bool {
        *self
            == ShortcutEntry {
                ran: self.ran,
                count: self.count,
                ..ShortcutEntry::new(self.seat, shortcut, None)
            }
    }
}
