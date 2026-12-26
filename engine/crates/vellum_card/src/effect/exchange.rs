//! [`Effect::ExchangeZones`]: the cards of two zones change places.

use super::{Effect, Players};
use crate::ids::Zone;

/// "Exchange your hand and graveyard"
/// ([CR 701.12d](https://yawgatog.com/resources/magic-rules/#R70112d)): "they can exchange the
/// cards even if one zone is empty." The cards of `first` and of `second` of each of `player`
/// change places at once. Harness Infinity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExchangeZones {
    pub player: Players,
    pub first: Zone,
    pub second: Zone,
}

/// "Exchange your hand and graveyard".
pub const fn exchange_hand_and_graveyard() -> Effect {
    Effect::ExchangeZones(ExchangeZones {
        player: Players::You,
        first: Zone::Hand,
        second: Zone::Graveyard,
    })
}
