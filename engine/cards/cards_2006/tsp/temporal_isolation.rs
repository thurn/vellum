// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Isolation {1}{W}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature has shadow. (It can block or be blocked by only creatures with shadow.)
//! Prevent all damage that would be dealt by enchanted creature.
// End of the generated card header.
// Provisional (unread 59a44fe244e9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TemporalIsolation
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHADOW)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: None,
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
