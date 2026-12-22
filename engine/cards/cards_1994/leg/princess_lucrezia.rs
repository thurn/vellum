// Generated from the card store by `just card header`: notes go below the end marker.
//! Princess Lucrezia {3}{U}{U}{B}
//! Legendary Creature — Human Wizard, 5/4
//!
//! {T}: Add {U}.
// End of the generated card header.
// Phase draft 82e036a96404: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrincessLucrezia
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])
    .card();
