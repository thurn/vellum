// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Negator {2}{B}
//! Creature — Phyrexian Horror, 5/5
//!
//! Trample
//! Whenever this creature is dealt damage, sacrifice that many permanents.
// End of the generated card header.
// Provisional (unread e386e99ee784, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianNegator
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::SacrificeChosen {
            player: you(),
            filter: Filter::Any,
            count: Amount::Carried,
            distinct_types: Types::NONE,
            other: false,
        }),
    ])
    .card();
