// Generated from the card store by `just card header`: notes go below the end marker.
//! Moriok Replica {3}
//! Artifact Creature — Warrior, 2/2
//!
//! {1}{B}, Sacrifice this creature: You draw two cards and you lose 2 life.
// End of the generated card header.
// Provisional (unread 8075b682f684, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoriokReplica
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .effect(&sequence(&[draw(you(), 2), lose_life(you(), 2)])),
    ])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
