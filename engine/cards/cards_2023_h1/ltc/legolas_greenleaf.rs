// Generated from the card store by `just card header`: notes go below the end marker.
//! Legolas Greenleaf {2}{G}
//! Legendary Creature — Elf Archer, 2/2
//!
//! Reach
//! Legolas can't be blocked by creatures with power 2 or less.
//! Whenever another legendary creature you control enters, put a +1/+1 counter on Legolas.
//! Whenever Legolas deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANOTHER_LEGEND: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::LegolasGreenleaf
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::triggered(&ANOTHER_LEGEND).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
