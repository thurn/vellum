// Generated from the card store by `just card header`: notes go below the end marker.
//! Belltower Sphinx {4}{U}
//! Creature — Sphinx, 2/5
//!
//! Flying
//! Whenever a source deals damage to this creature, that source's controller mills that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelltowerSphinx
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            vellum_card::Subject::This,
            false,
        ))
        .effect(&Effect::Mill {
            player: Players::ControllerOf(Objects::TriggeredOn),
            count: Amount::Carried,
        })],
    )
    .card();
