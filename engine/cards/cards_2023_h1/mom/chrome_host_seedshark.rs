// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Host Seedshark {2}{U}
//! Creature — Phyrexian Shark, 2/4
//!
//! Flying
//! Whenever you cast a noncreature spell, incubate X, where X is that spell's mana value. (Create
//! an Incubator token with X +1/+1 counters on it and "{2}: Transform this token." It transforms
//! into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread e027b524b416, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeHostSeedshark
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&Effect::Keyword(&crate::tokens::incubate(
                Amount::ManaValue(Objects::TriggeredOn),
            ))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
