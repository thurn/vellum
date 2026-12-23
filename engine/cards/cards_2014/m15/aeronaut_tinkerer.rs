// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeronaut Tinkerer {2}{U}
//! Creature — Human Artificer, 2/3
//!
//! This creature has flying as long as you control an artifact. (It can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Phase draft 3c7194c628e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AeronautTinkerer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
