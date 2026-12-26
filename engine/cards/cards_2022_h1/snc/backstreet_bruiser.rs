// Generated from the card store by `just card header`: notes go below the end marker.
//! Backstreet Bruiser {1}{U}
//! Creature — Octopus Rogue, 3/3
//!
//! Defender
//! As long as there are two or more counters among creatures you control, this creature can attack
//! as though it didn't have defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackstreetBruiser
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::AllCounters(&permanents(creature_you_control())),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
    ])
    .card();
