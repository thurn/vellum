// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Braggart {4}{R}
//! Creature — Lizard Warrior, 5/5
//!
//! Whenever this creature attacks, if it's not suspected, you may suspect it. (A suspected creature
//! has menace and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NOT_SUSPECTED: Condition = Condition::Is(this(), Filter::Not(&Filter::Suspected));

pub static CARD: CardDef = Printed::RubblebeltBraggart
    .abilities(&[whenever_attacks(&may(
        you(),
        &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
            this(),
        ))),
    ))
    .only_if(&NOT_SUSPECTED)])
    .card();
