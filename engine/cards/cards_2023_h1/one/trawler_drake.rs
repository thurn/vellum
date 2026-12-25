// Generated from the card store by `just card header`: notes go below the end marker.
//! Trawler Drake {2}{U}
//! Creature — Phyrexian Drake, 0/0
//!
//! Flying
//! This creature enters with an oil counter on it.
//! This creature gets +1/+1 for each oil counter on it.
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrawlerDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Oil),
                &Amount::Counters(Objects::This, CounterKind::Oil),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
