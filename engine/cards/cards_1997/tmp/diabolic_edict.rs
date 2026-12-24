// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Edict {1}{B}
//! Instant
//!
//! Target player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (unread 630e08fedeb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicEdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE),
            1,
        ))])
    .card();
