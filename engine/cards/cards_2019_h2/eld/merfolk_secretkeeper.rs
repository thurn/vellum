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
// Provisional (unread c352d48193df, rulings, ui): `just set debt` says what is left to settle.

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
