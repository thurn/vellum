// Generated from the card store by `just card header`: notes go below the end marker.
//! Defang {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Prevent all damage that would be dealt by enchanted creature.
// End of the generated card header.
// Provisional (unread 83f905da463d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::Defang
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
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
