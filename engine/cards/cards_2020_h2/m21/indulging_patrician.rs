// Generated from the card store by `just card header`: notes go below the end marker.
//! Indulging Patrician {1}{W}{B}
//! Creature — Vampire Noble, 1/4
//!
//! Flying
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! At the beginning of your end step, if you gained 3 or more life this turn, each opponent loses 3
//! life.
// End of the generated card header.
// Provisional (unread 5c9a1fc4dd73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndulgingPatrician
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&lose_life(each_opponent(), 3)),
    ])
    .card();
