// Generated from the card store by `just card header`: notes go below the end marker.
//! Curfew {U}
//! Instant
//!
//! Each player returns a creature they control to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Curfew
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &choose(
                that_player(),
                permanents_controlled_by(&that_player(), creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
        ),
        return_to_hand(those()),
    ]))])
    .card();
