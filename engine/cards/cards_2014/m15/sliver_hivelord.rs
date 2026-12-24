// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Hivelord {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 5/5
//!
//! Sliver creatures you control have indestructible. (Damage and effects that say "destroy" don't
//! destroy them.)
// End of the generated card header.
// Provisional (unread 3767ab28db91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliverHivelord
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .card();
