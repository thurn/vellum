// Generated from the card store by `just card header`: notes go below the end marker.
//! Mudhole {2}{R}
//! Instant
//!
//! Target player exiles all land cards from their graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mudhole
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&exile(cards_in(
            Zone::Graveyard,
            &target_player(),
            Filter::Types(Types::LAND),
        )))])
    .card();
