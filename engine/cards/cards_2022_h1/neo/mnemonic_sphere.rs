// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Sphere {1}{U}
//! Artifact
//!
//! {1}{U}, Sacrifice this artifact: Draw two cards.
//! Channel — {U}, Discard this card: Draw a card.
// End of the generated card header.
// Provisional (unread 0c839b92c5a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MnemonicSphere
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::SACRIFICE]))
            .effect(&draw(you(), 2)),
        Ability::channel(mana("{U}")).effect(&draw(you(), 1)),
    ])
    .card();
