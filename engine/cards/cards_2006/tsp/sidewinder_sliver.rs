// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidewinder Sliver {W}
//! Creature — Sliver, 1/1
//!
//! All Sliver creatures have flanking. (Whenever a creature without flanking blocks a Sliver, the
//! blocking creature gets -1/-1 until end of turn.)
// End of the generated card header.
// Provisional (unread 987550d90db4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidewinderSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[
            Modification::AddKeywords(Keywords::FLANKING),
            Modification::grant(0),
        ],
    })])
    .grants(&[Ability::flanking()])
    .card();
