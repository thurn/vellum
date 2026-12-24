// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin's Automaton {4}
//! Artifact Creature — Homunculus, 3/3
//!
//! As long as you control a Dovin planeswalker, this creature gets +2/+2 and has vigilance.
//! (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Provisional (unread 51659dd199fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DovinsAutomaton
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Dovin),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
