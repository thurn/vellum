// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield of the Avatar {1}
//! Artifact — Equipment
//!
//! If a source would deal damage to equipped creature, prevent X of that damage, where X is the
//! number of creatures you control.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Damage to equipped creature", from any source.
static TO_EQUIPPED: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::ShieldOfTheAvatar
    .abilities(&[
        Ability::replacing(&Replacement::prevents_counted_damage(
            &TO_EQUIPPED,
            &Amount::Count(&permanents(creature_you_control())),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
