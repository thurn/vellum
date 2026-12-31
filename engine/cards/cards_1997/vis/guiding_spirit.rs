// Generated from the card store by `just card header`: notes go below the end marker.
//! Guiding Spirit {1}{W}{U}
//! Creature — Angel Spirit, 1/2
//!
//! Flying
//! {T}: If the top card of target player's graveyard is a creature card, put that card on top of
//! that player's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The top card itself, whatever it is: a creature card below it doesn't count.
const TOP: Objects = Objects::GraveyardTop {
    players: &target_player(),
    filter: Filter::Any,
};

pub static CARD: CardDef = Printed::GuidingSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&if_then(
            Condition::Is(TOP, creature()),
            &put_into_library(TOP, LibraryPosition::Top),
        ))])
    .card();
