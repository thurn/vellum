// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Realm {2}
//! Artifact — Equipment
//!
//! If a source would deal damage to equipped creature, prevent 2 of that damage.
//! Equip {1}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Damage to equipped creature", from any source.
static TO_EQUIPPED: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::ShieldOfTheRealm
    .abilities(&[
        Ability::replacing(&Replacement::prevents_some_damage(&TO_EQUIPPED, 2)),
        Ability::equip(mana("{1}")),
    ])
    .card();
