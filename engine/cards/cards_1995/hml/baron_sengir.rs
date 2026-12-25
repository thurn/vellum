// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron Sengir {5}{B}{B}{B}
//! Legendary Creature — Vampire Noble, 5/5
//!
//! Flying
//! Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter on Baron
//! Sengir.
//! {T}: Regenerate another target Vampire.
// End of the generated card header.
// Provisional (unread 3ee5ebf4f70b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::BaronSengir
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(
            this(),
            CounterKind::PlusTwoPlusTwo,
            1,
        )),
        Ability::activated(Cost::TAP)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Subtype(Subtype::Vampire)).other(),
            )
            .effect(&regenerate(target())),
    ])
    .card();
