// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivid Flying Fish {1}{U}
//! Creature — Fish Lizard, 1/1
//!
//! This creature has flying as long as it's attacking. (It can't be blocked except by creatures
//! with flying or reach.)
// End of the generated card header.
// Provisional (unread d9cb0d80bf9a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VividFlyingFish
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Attacking)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
