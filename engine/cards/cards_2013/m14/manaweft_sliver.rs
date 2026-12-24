// Generated from the card store by `just card header`: notes go below the end marker.
//! Manaweft Sliver {1}{G}
//! Creature — Sliver, 1/1
//!
//! Sliver creatures you control have "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 9b34167d86e5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaweftSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
