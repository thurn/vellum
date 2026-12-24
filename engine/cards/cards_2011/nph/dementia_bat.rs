// Generated from the card store by `just card header`: notes go below the end marker.
//! Dementia Bat {4}{B}
//! Creature — Phyrexian Bat, 2/2
//!
//! Flying
//! {4}{B}, Sacrifice this creature: Target player discards two cards.
// End of the generated card header.
// Provisional (unread 85ad35bfb45b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DementiaBat
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2)),
    ])
    .card();
