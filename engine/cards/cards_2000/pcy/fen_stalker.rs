// Generated from the card store by `just card header`: notes go below the end marker.
//! Fen Stalker {3}{B}
//! Creature — Nightstalker, 3/2
//!
//! This creature has fear as long as you control no untapped lands. (It can't be blocked except by
//! artifact creatures and/or black creatures.)
// End of the generated card header.
// Provisional (unread 294766c7a0c4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FenStalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Tapped),
                ]),
            }),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FEAR)],
    })])
    .card();
