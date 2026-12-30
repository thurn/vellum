// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Osprey {U}
//! Creature — Bird, 1/1
//!
//! This creature has flying as long as it's enchanted.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FledglingOsprey
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
