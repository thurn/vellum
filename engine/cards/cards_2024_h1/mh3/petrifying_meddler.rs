// Generated from the card store by `just card header`: notes go below the end marker.
//! Petrifying Meddler {4}{U}
//! Creature — Eldrazi, 4/5
//!
//! Devoid (This card has no color.)
//! When you cast this spell, tap up to one target creature and put a stun counter on it. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
//! Reach
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PetrifyingMeddler
    .keywords(Keywords::DEVOID.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
