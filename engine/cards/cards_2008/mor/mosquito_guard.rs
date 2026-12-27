// Generated from the card store by `just card header`: notes go below the end marker.
//! Mosquito Guard {W}
//! Creature — Kithkin Soldier, 1/1
//!
//! First strike
//! Reinforce 1—{1}{W} ({1}{W}, Discard this card: Put a +1/+1 counter on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MosquitoGuard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::reinforce(1, mana("{1}{W}"))])
    .card();
