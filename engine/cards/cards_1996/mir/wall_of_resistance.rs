// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Resistance {1}{W}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Flying
//! At the beginning of each end step, if this creature was dealt damage this turn, put a +0/+1
//! counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfResistance
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Is(this(), Filter::DealtDamageThisTurn))
            .effect(&add_counters(this(), CounterKind::PlusZeroPlusOne, 1)),
    ])
    .card();
