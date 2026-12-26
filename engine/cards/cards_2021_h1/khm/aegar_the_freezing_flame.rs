// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegar, the Freezing Flame {1}{U}{R}
//! Legendary Creature — Giant Wizard, 3/3
//!
//! Whenever a creature or planeswalker an opponent controls is dealt excess damage, if a Giant,
//! Wizard, or spell you controlled dealt damage to it this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Giant, Wizard, or spell you controlled": read as the damage was dealt.
const YOUR_SOURCE: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Giant),
        Filter::Subtype(Subtype::Wizard),
        Filter::InZone(Zone::Stack),
    ]),
    yours(),
]);

const DEALT_EXCESS: Trigger = Trigger::is_dealt_excess_damage(Filter::All(&[
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
    Filter::Whose(&Players::EachOpponent),
]));
const DAMAGED_BY_YOURS: Condition = Condition::Is(
    Objects::TriggeredOn,
    Filter::DealtDamageByMatchingThisTurn(&YOUR_SOURCE),
);

pub static CARD: CardDef = Printed::AegarTheFreezingFlame
    .abilities(&[Ability::triggered(&DEALT_EXCESS)
        .only_if(&DAMAGED_BY_YOURS)
        .effect(&draw(you(), 1))])
    .card();
