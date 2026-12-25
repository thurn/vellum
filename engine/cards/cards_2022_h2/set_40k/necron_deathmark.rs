// Generated from the card store by `just card header`: notes go below the end marker.
//! Necron Deathmark {3}{B}{B}
//! Artifact Creature — Necron, 5/3
//!
//! Flash
//! Synaptic Disintegrator — When this creature enters, destroy up to one target creature and target
//! player mills three cards.
// End of the generated card header.
// Provisional (unread a368c580857d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecronDeathmark
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            destroy(target()),
            mill(nth_target_player(1), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Synaptic Disintegrator")])
    .card();
