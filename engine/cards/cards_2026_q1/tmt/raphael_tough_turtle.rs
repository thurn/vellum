// Generated from the card store by `just card header`: notes go below the end marker.
//! Raphael, Tough Turtle {1}{R}
//! Legendary Creature — Mutant Ninja Turtle, 1/3
//!
//! Alliance — Whenever another creature you control enters, Raphael deals 1 damage to target
//! opponent.
// End of the generated card header.
// Provisional (unread fcd04ae227bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RaphaelToughTurtle
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
