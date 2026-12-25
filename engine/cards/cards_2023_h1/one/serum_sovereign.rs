// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum Sovereign {4}{U}
//! Creature — Phyrexian Sphinx, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! {U}, Remove an oil counter from this creature: Draw a card, then scry 2.
// End of the generated card header.
// Provisional (unread 1c84f61c853d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::remove(CounterKind::Oil)]))
            .effect(&sequence(&[draw(you(), 1), scry(you(), 2)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
