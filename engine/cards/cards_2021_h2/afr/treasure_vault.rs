// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Vault
//! Artifact Land
//!
//! {T}: Add {C}.
//! {X}{X}, {T}, Sacrifice this land: Create X Treasure tokens.
// End of the generated card header.
// Provisional (unread bab3d1a664c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TreasureVault
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{X}{X}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
