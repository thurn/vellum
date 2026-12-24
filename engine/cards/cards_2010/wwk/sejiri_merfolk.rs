// Generated from the card store by `just card header`: notes go below the end marker.
//! Sejiri Merfolk {1}{U}
//! Creature — Merfolk Soldier, 2/1
//!
//! As long as you control a Plains, this creature has first strike and lifelink. (Damage dealt by a
//! creature with lifelink also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (unread cf324367a17a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SejiriMerfolk
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(
            Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
        )],
    })])
    .card();
