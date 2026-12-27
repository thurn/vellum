// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Possession {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Prevent all combat damage that would be dealt to and dealt by enchanted creature.
// End of the generated card header.
// Provisional (unread 1270033dde64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::GhostlyPossession
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .in_paragraph_before(),
    ])
    .card();
