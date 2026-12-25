// Generated from the card store by `just card header`: notes go below the end marker.
//! Vintara Snapper {G}{G}
//! Creature — Turtle, 2/2
//!
//! This creature has shroud as long as you control no untapped lands. (It can't be the target of
//! spells or abilities.)
// End of the generated card header.
// Provisional (unread 395dc0c55bca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VintaraSnapper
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
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
