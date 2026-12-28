// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Armor {6}
//! Artifact
//!
//! If a source would deal damage to you, prevent 1 of that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};
pub static CARD: CardDef = Printed::UrzasArmor
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &TO_YOU, 1,
    ))])
    .card();
