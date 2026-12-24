// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian of the Great Conduit {3}{G}
//! Creature — Elemental, 2/4
//!
//! Reach (This creature can block creatures with flying.)
//! As long as you control a Nissa planeswalker, this creature gets +2/+0 and has vigilance.
//! (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Provisional (unread 48c3573cf070, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuardianOfTheGreatConduit
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Nissa),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
