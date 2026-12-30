// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Giant {4}{R}{R}
//! Creature — Giant, 4/4
//!
//! If a source would deal 3 or less damage to this creature, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Damage to this creature."
static TO_THIS: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(this())),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::CallousGiant
    .abilities(&[Ability::replacing(&Replacement::prevents_damage_up_to(
        &TO_THIS, 3,
    ))])
    .card();
