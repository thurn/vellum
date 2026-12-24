// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeronaut Tinkerer {2}{U}
//! Creature — Human Artificer, 2/3
//!
//! This creature has flying as long as you control an artifact. (It can't be blocked except by
//! creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 3c7194c628e0, rulings, ui): `just set debt` says what is left to settle.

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
