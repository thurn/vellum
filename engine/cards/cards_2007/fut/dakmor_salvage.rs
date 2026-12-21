// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Salvage
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 8fbe4492646b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorSalvage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::dredge(2)),
    ])
    .card();
