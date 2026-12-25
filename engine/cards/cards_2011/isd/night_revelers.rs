// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Revelers {4}{R}
//! Creature — Vampire, 4/4
//!
//! This creature has haste as long as an opponent controls a Human.
// End of the generated card header.
// Provisional (unread a7d799c38e47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightRevelers
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
