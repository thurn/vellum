// Generated from the card store by `just card header`: notes go below the end marker.
//! Crowned Ceratok {3}{G}
//! Creature — Rhino, 4/3
//!
//! Trample
//! Each creature you control with a +1/+1 counter on it has trample.
// End of the generated card header.
// Provisional (unread 53c5f9af003a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownedCeratok
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
