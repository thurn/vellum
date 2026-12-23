// Generated from the card store by `just card header`: notes go below the end marker.
//! G'raha Tia {4}{W}
//! Legendary Creature — Cat Archer, 3/5
//!
//! Reach
//! The Allagan Eye — Whenever one or more other creatures and/or artifacts you control die, draw a
//! card. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHERS_DIE: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::AnyOf(&[creature(), Filter::Types(Types::ARTIFACT)]),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::GrahaTia
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&OTHERS_DIE)
        .triggers_once_each_turn()
        .effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "The Allagan Eye")])
    .card();
