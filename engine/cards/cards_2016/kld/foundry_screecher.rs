// Generated from the card store by `just card header`: notes go below the end marker.
//! Foundry Screecher {2}{B}
//! Creature — Bat, 2/1
//!
//! Flying
//! This creature gets +1/+0 as long as you control an artifact.
// End of the generated card header.
// Provisional (unread dd6251298247, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoundryScreecher
    .keywords(Keywords::FLYING)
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
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
