// Generated from the card store by `just card header`: notes go below the end marker.
//! Run Afoul {G}
//! Instant
//!
//! Target opponent sacrifices a creature of their choice with flying.
// End of the generated card header.
// Provisional (unread 2c0adf450484, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunAfoul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
            1,
        ))])
    .card();
