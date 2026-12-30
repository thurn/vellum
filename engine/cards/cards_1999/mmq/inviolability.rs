// Generated from the card store by `just card header`: notes go below the end marker.
//! Inviolability {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Prevent all damage that would be dealt to enchanted creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::Inviolability
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
