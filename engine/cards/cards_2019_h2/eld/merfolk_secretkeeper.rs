// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Secretkeeper {U}
//! Creature — Merfolk Wizard, 0/4
//!
//! Venture Deeper {U}
//! Sorcery — Adventure
//!
//! Target player mills four cards. (Then exile this card. You may cast the creature later from
//! exile.)
// End of the generated card header.
// Phase draft c352d48193df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MerfolkSecretkeeper,
    PrintedShape::MerfolkSecretkeeper,
    &[
        Printed::MerfolkSecretkeeper,
        Printed::VentureDeeper.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4))]),
    ],
);
