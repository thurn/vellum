// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindlash Sliver {B}
//! Creature — Sliver, 1/1
//!
//! All Slivers have "{1}, Sacrifice this permanent: Each player discards a card."
// End of the generated card header.
// Provisional (unread c78e30385975, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindlashSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .effect(&discard(each_player(), 1)),
    ])
    .card();
