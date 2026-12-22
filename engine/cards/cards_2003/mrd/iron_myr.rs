// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Myr {2}
//! Artifact Creature — Myr, 1/1
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 919765fbf5f2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronMyr
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
