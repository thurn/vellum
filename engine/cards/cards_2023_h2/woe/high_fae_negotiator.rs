// Generated from the card store by `just card header`: notes go below the end marker.
//! High Fae Negotiator {3}{B}{B}
//! Creature — Faerie Warlock, 3/5
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! Flying
//! When this creature enters, if it was bargained, each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighFaeNegotiator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Bargain))
        .effect(&sequence(&[
            lose_life(each_opponent(), 3),
            gain_life(you(), 3),
        ]))])
    .casting(&[CastingOption::Bargain])
    .card();
