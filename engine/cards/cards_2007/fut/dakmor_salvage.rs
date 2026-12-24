// Generated from the card store by `just card header`: notes go below the end marker.
//! Dakmor Salvage
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! Dredge 2 (If you would draw a card, you may mill two cards instead. If you do, return this card
//! from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 8fbe4492646b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DakmorSalvage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::replacing(&Replacement::dredge(2)),
    ])
    .card();
