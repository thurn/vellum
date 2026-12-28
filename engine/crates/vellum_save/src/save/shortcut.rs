//! A shortcut's run as the choice log records it ([`ShortcutEntry`]): a human proposed a
//! loop of their cards, the other players answered, and the session repeated it for them
//! (`vellum_card::ShortcutDef`).

use serde::{Deserialize, Serialize};
use vellum_card::ShortcutDef;

use super::ZoneName;
use vellum_protocol::protocol::ShortcutResponse;

/// One run of a shortcut, one entry of the choice log for the whole loop. Replay finds
/// the shortcut again by its card and pieces among those the game offers, and runs it again from
/// the same position with the same seed. The answers the session gave the proposer in the loop
/// are not recorded: they follow from the shortcut's definition and its picks. The other
/// players' answers in the iteration they decide in are recorded after this entry as ordinary
/// entries.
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
    /// The alternative the proposer chose for each of the shortcut's options, since version
    /// 21; none is each option's default.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<u8>,
    /// The seat of the opponent the proposer chose, since version 21; none where they chose
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opponent: Option<u8>,
    /// Each other player's answer to the proposal, in turn order after the proposer, since
    /// version 21.
    #[serde(default)]
    pub responses: Vec<Responded>,
}

/// One player's answer to a shortcut's proposal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Responded {
    pub seat: u8,
    pub response: ShortcutResponse,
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
            picks: Vec::new(),
            opponent: None,
            responses: Vec::new(),
        }
    }

    /// Whether this entry records a run of `shortcut`: its card and pieces.
    pub fn is_of(&self, shortcut: &ShortcutDef) -> bool {
        let of = ShortcutEntry::new(self.seat, shortcut, None);
        self.card == of.card && self.pieces == of.pieces
    }
}
