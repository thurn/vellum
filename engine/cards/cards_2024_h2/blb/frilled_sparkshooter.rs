// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Sparkshooter {3}{R}
//! Creature — Lizard Archer, 3/3
//!
//! Reach, menace
//! This creature enters with a +1/+1 counter on it if an opponent lost life this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledSparkshooter
    .keywords(Keywords::REACH.union(Keywords::MENACE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::LostLifeThisTurn(Players::EachOpponent))])
    .card();
