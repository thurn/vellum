// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhino, Barreling Brute {3}{R}{R}{G}{G}
//! Legendary Creature — Human Villain, 6/7
//!
//! Vigilance, trample, haste
//! Whenever Rhino attacks, if you've cast a spell with mana value 4 or greater this turn, draw a
//! card.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhinoBarrelingBrute
    .keywords(
        Keywords::HASTE
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::CastSpellThisTurn(
            Players::You,
            &mana_value_at_least(4),
        ))
        .effect(&draw(you(), 1))])
    .card();
