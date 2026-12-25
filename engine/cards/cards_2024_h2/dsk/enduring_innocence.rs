// Generated from the card store by `just card header`: notes go below the end marker.
//! Enduring Innocence {1}{W}{W}
//! Enchantment Creature — Sheep Glimmer, 2/1
//!
//! Lifelink
//! Whenever one or more other creatures you control with power 2 or less enter, draw a card. This
//! ability triggers only once each turn.
//! When Enduring Innocence dies, if it was a creature, return it to the battlefield under its
//! owner's control. It's an enchantment. (It's not a creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::EnduringInnocence
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .triggers_once_each_turn()
            .effect(&draw(you(), 1)),
        returns_as_an_enchantment(),
    ])
    .card();
