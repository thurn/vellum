// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret's Strider {3}
//! Artifact Creature — Golem, 3/1
//!
//! As long as you control a Tezzeret planeswalker, this creature has menace. (It can't be blocked
//! except by two or more creatures.)
// End of the generated card header.
// Provisional (unread dd2f987f98fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretsStrider
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Tezzeret),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::MENACE)],
    })])
    .card();
