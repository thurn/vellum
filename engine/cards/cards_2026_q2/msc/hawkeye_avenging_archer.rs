// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye, Avenging Archer {2}{U}{R}
//! Legendary Creature — Human Archer Hero, 3/4
//!
//! Reach
//! Whenever a creature an opponent controls dies, if Hawkeye dealt damage to it this turn, draw a
//! card.
//! {T}: Hawkeye deals 1 damage to any target.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGED_BY_HIM: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        Filter::DealtDamageByThisThisTurn,
    ])),
);

pub static CARD: CardDef = Printed::HawkeyeAvengingArcher
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&DAMAGED_BY_HIM).effect(&draw(you(), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
