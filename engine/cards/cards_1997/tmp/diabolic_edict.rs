// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Edict {1}{B}
//! Instant
//!
//! Target player sacrifices a creature of their choice.
// End of the generated card header.
// Phase draft 630e08fedeb7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
