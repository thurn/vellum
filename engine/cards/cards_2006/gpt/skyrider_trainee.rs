// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyrider Trainee {4}{W}
//! Creature — Human Soldier, 3/3
//!
//! This creature has flying as long as it's enchanted.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyriderTrainee
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
