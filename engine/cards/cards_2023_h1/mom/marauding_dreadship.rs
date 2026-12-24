// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Dreadship {2}{R}
//! Artifact — Vehicle, 4/1
//!
//! Haste
//! When this Vehicle enters, incubate 2. (Create an Incubator token with two +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 19b8c14e2463, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaraudingDreadship
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
