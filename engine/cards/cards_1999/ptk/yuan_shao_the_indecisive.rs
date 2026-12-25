// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuan Shao, the Indecisive {4}{R}
//! Legendary Creature — Human Soldier, 2/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Each creature you control can't be blocked by more than one creature.
// End of the generated card header.
// Provisional (unread 69a3be1dc954, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuanShaoTheIndecisive
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::rule_change(&blocked_by(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        BlockedBy::AtMost(1),
    ))])
    .card();
