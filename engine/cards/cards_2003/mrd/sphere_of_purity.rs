// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of Purity {3}{W}
//! Enchantment
//!
//! If an artifact would deal damage to you, prevent 1 of that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static FROM_ARTIFACTS: DamageMatch = DamageMatch {
    source: Filter::Types(Types::ARTIFACT),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::SphereOfPurity
    .abilities(&[Ability::replacing(&Replacement::prevents_some_damage(
        &FROM_ARTIFACTS,
        1,
    ))])
    .card();
