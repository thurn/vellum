//! What parley counts: "each player reveals the top card of their library. For each nonland card
//! revealed this way, [reward]. Then each player draws a card."

use crate::effect::build::{matching, nonland};
use crate::effect::{Amount, Objects, Players};
use crate::{Filter, Types};

/// How many nonland cards every player revealed in this resolution, together: how often a parley
/// ability gives its reward "for each nonland card revealed this way". Read it before the draws,
/// which make each card a new object (see CR 400.7). Selvala, Explorer Returned.
pub const NONLAND_REVEALED_COUNT: Amount = Amount::Count(&matching(
    &Objects::RevealedBy(&Players::EachPlayer),
    nonland(),
));

/// How many land cards every player revealed in this resolution, together: how often Phabine,
/// Boss's Confidant's parley gives its token "for each land card revealed this way".
pub const LAND_REVEALED_COUNT: Amount = Amount::Count(&matching(
    &Objects::RevealedBy(&Players::EachPlayer),
    Filter::Types(Types::LAND),
));
