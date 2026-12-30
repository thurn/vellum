// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Link {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! All damage that would be dealt to enchanted creature is dealt to its controller instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreacherousLink
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::redirects_damage_to_its_controller(
            &DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                ..DamageMatch::ANY
            },
        )),
    ])
    .card();
