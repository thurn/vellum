// Generated from the card store by `just card header`: notes go below the end marker.
//! Atraxa, Praetors' Voice {G}{W}{U}{B}
//! Legendary Creature — Phyrexian Angel Horror, 4/4
//!
//! Flying, vigilance, deathtouch, lifelink
//! At the beginning of your end step, proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread c17ba5931985, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AtraxaPraetorsVoice
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&Effect::Proliferate),
    ])
    .card();
