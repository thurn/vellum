//! The party that a card counts.

use serde::{Deserialize, Serialize};

/// The party of the player whose card counts one ([CR 700.8]): "A player's party consists of up
/// to one Cleric creature that player controls, up to one Rogue creature they control, up to one
/// Warrior creature they control, and up to one Wizard creature they control."
///
/// [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PartyView {
    /// The number of creatures in the party, at most 4.
    pub size: u8,
    /// The creature types of which one more creature would make the party larger, by name. None
    /// for a full party.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub openings: Vec<String>,
}
