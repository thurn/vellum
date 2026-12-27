// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrenton Bombardier {2}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! Flying
//! Reinforce 2—{2}{W} ({2}{W}, Discard this card: Put two +1/+1 counters on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurrentonBombardier
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::reinforce(2, mana("{2}{W}"))])
    .card();
