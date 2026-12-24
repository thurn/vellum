// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguinary Priest {3}{B}
//! Creature — Astartes Cleric, 2/4
//!
//! Lifelink
//! Blood Chalice — Whenever another creature you control dies, this creature deals 1 damage to any
//! target.
// End of the generated card header.
// Provisional (unread a48dbcb46a8f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::SanguinaryPriest
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .flavor_words(&[FlavorWord::new(0, "Blood Chalice")])
    .card();
