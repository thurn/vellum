// Generated from the card store by `just card header`: notes go below the end marker.
//! Combat Courier {1}
//! Artifact Creature — Construct, 1/1
//!
//! {2}, Sacrifice this creature: Draw a card.
//! Unearth {U} ({U}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Phase draft 49526fd84076: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CombatCourier
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
        Ability::unearth(mana("{U}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
