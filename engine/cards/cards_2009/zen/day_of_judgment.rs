// Generated from the card store by `just card header`: notes go below the end marker.
//! Day of Judgment {2}{W}{W}
//! Sorcery
//!
//! Destroy all creatures.
// End of the generated card header.

use crate::prelude::*;

/// Implemented for generated scenarios that destroy every creature after a regeneration ability
/// resolves, so the creature that got the shield is the one that stays.
pub static CARD: CardDef = Printed::DayOfJudgment
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE))))])
    .card();
