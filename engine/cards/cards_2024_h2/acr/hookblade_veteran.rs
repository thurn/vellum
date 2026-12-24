// Generated from the card store by `just card header`: notes go below the end marker.
//! Hookblade Veteran {U}
//! Creature — Human Assassin, 1/2
//!
//! During your turn, this creature has flying. (It can't be blocked except by creatures with flying
//! or reach.)
// End of the generated card header.
// Provisional (unread 42281cfd3d13, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HookbladeVeteran
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
