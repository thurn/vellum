// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldrazi Aggressor {2}{R}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! This creature has haste as long as you control another colorless creature.
// End of the generated card header.
// Provisional (unread fa220fef011e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EldraziAggressor
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colorless,
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
