// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate Hound {2}{W}
//! Creature — Dog, 1/1
//!
//! Creatures you control have vigilance as long as this creature is enchanted.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GateHound
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature_you_control()),
        condition: Some(Condition::Is(
            Objects::This,
            Filter::Enchanted { ours: false },
        )),
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
