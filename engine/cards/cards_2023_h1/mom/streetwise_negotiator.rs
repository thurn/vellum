// Generated from the card store by `just card header`: notes go below the end marker.
//! Streetwise Negotiator {1}{G}
//! Creature — Cat Citizen, 0/2
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! This creature assigns combat damage equal to its toughness rather than its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRANTED: Ability =
    Ability::rule_change(&assigns_combat_damage(Objects::This, Assigns::Toughness));

pub static CARD: CardDef = Printed::StreetwiseNegotiator
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        GRANTED,
    ])
    .grants(&[GRANTED])
    .card();
