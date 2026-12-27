// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart of Light {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Prevent all damage that would be dealt to and dealt by enchanted creature.
// End of the generated card header.
// Provisional (unread bc37bef1c8b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::HeartOfLight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                combat: None,
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: None,
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .in_paragraph_before(),
    ])
    .card();
