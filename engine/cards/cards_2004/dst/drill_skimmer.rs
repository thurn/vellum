// Generated from the card store by `just card header`: notes go below the end marker.
//! Drill-Skimmer {4}
//! Artifact Creature — Thopter, 2/1
//!
//! Flying
//! This creature has shroud as long as you control another artifact creature. (It can't be the
//! target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 475efc90008e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrillSkimmer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .card();
