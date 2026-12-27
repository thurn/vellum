// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Replica {3}
//! Artifact Creature — Cleric, 2/2
//!
//! {W}, Sacrifice this creature: Prevent all damage a source of your choice would deal to you this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .effect(&prevent_all_from_chosen_source(Recipients::Players(you()))),
    ])
    .card();
