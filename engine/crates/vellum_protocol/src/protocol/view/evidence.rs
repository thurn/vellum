//! The evidence that a card's cost asks its player to collect, beside what they could collect.

use serde::{Deserialize, Serialize};

/// How much evidence the viewer could collect for a card, and how much it needs
/// ([CR 701.59a]): "To “collect evidence N” means to exile any number of cards from your
/// graveyard with total mana value N or greater."
///
/// [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceView {
    /// The total mana value of the cards in the viewer's graveyard that could be exiled.
    pub total: u64,
    /// The N of "collect evidence N".
    pub need: u8,
}
