// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambassador Laquatus {1}{U}{U}
//! Legendary Creature — Merfolk Wizard, 1/3
//!
//! {3}: Target player mills three cards.
// End of the generated card header.
// Phase draft 30b8946ee393: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbassadorLaquatus
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3))])
    .card();
