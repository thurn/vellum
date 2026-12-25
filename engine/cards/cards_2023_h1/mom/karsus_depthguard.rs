// Generated from the card store by `just card header`: notes go below the end marker.
//! Karsus Depthguard {2}{R}
//! Creature — Lizard Warrior, 4/3
//!
//! Defender
//! As long as this creature's power is 5 or greater, it can attack as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarsusDepthguard
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Power(Objects::This),
            Comparison::AtLeast,
            Amount::Fixed(5),
        )),
    ])
    .card();
