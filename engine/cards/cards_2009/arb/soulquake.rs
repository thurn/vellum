// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulquake {3}{U}{U}{B}{B}
//! Sorcery
//!
//! Return all creatures on the battlefield and all creature cards in graveyards to their owners'
//! hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulquake
    .abilities(&[Ability::spell().effect(&return_to_hand(Objects::And(
        &permanents(Filter::Types(Types::CREATURE)),
        &Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Types(Types::CREATURE),
        },
    )))])
    .card();
