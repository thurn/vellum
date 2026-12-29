// Generated from the card store by `just card header`: notes go below the end marker.
//! Shriekwood Devourer {5}{G}{G}
//! Creature — Treefolk, 7/5
//!
//! Trample
//! Whenever you attack with one or more creatures, untap up to X lands, where X is the greatest
//! power among those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShriekwoodDevourer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::attack_with(
        Players::You,
        creature(),
        Declared::ANY,
    ))
    .where_x()
    .effect(&Effect::UntapUpTo {
        player: you(),
        count: Amount::Greatest(Stat::Power, &Objects::Carried),
        permanents: permanents(Filter::Types(Types::LAND)),
    })])
    .card();
