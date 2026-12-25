// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Obliterator {B}{B}{B}{B}
//! Creature — Phyrexian Horror, 5/5
//!
//! Trample
//! Whenever a source deals damage to this creature, that source's controller sacrifices that many
//! permanents of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianObliterator
    .keywords(Keywords::TRAMPLE)
    .abilities(
        &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            vellum_card::Subject::This,
            false,
        ))
        .effect(&Effect::SacrificeChosen {
            player: Players::ControllerOf(Objects::TriggeredOn),
            filter: Filter::Any,
            count: Amount::Carried,
            distinct_types: Types::NONE,
            other: false,
        })],
    )
    .card();
