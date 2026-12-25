// Generated from the card store by `just card header`: notes go below the end marker.
//! Palladia-Mors {2}{R}{R}{G}{G}{W}{W}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying, trample
//! At the beginning of your upkeep, sacrifice Palladia-Mors unless you pay {R}{G}{W}.
// End of the generated card header.
// Provisional (unread e167c29ae5c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PalladiaMors
        .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{R}{G}{W}"))),
        ])
        .card();
