// Generated from the card store by `just card header`: notes go below the end marker.
//! Mnemonic Sliver {2}{U}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{2}, Sacrifice this permanent: Draw a card."
// End of the generated card header.
// Provisional (unread 769035766cf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MnemonicSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
