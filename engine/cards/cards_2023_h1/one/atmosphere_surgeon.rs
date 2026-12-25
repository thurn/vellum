// Generated from the card store by `just card header`: notes go below the end marker.
//! Atmosphere Surgeon {1}{U}
//! Creature — Phyrexian Wizard, 2/1
//!
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! Remove an oil counter from this creature: Target creature gains flying until end of turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 591ed34823fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtmosphereSurgeon
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Oil)]))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
