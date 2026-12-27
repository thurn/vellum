// Generated from the card store by `just card header`: notes go below the end marker.
//! Geth's Verdict {B}{B}
//! Instant
//!
//! Target player sacrifices a creature of their choice and loses 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GethsVerdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            lose_life(target_player(), 1),
        ]))])
    .card();
