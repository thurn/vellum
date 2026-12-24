// Generated from the card store by `just card header`: notes go below the end marker.
//! Crustacean Commando {1}{U}
//! Creature — Crab Mutant Soldier, 0/3
//!
//! When this creature enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice
//! this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 084c8c854c83, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::CrustaceanCommando
    .abilities(&[when_enters(&create_tokens(you(), &MUTAGEN, 1))])
    .card()
    .creating(&[&MUTAGEN]);
