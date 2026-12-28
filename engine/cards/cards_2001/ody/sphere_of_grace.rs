// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Grace {3}{W}
//! Enchantment
//!
//! If a black source would deal damage to you, prevent 2 of that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Colors(Colors::BLACK),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::SphereOfGrace
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &TO_YOU, 2,
    ))])
    .card();
