// Generated from the card store by `just card header`: notes go below the end marker.
//! Stature, Young Avenger {1}{R/G}
//! Legendary Creature — Human Hero, 2/2
//!
//! Reach (This creature can block creatures with flying.)
//! Whenever you cast a noncreature spell, Stature has base power and toughness 4/4 until end of
//! turn.
// End of the generated card header.
// Provisional (unread 2e46ba0edfcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StatureYoungAvenger
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(4),
                &Amount::Fixed(4),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
