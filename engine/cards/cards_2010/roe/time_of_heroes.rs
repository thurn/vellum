// Generated from the card store by `just card header`: notes go below the end marker.
//! Time of Heroes {1}{W}
//! Enchantment
//!
//! Each creature you control with a level counter on it gets +2/+2.
// End of the generated card header.
// Provisional (unread c95cba41068c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeOfHeroes
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::Level),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
