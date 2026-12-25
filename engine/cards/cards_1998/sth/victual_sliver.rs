// Generated from the card store by `just card header`: notes go below the end marker.
//! Victual Sliver {G}{W}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{2}, Sacrifice this permanent: You gain 4 life."
// End of the generated card header.
// Provisional (unread 69f9b7f04a61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictualSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Sliver)),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 4)),
    ])
    .card();
