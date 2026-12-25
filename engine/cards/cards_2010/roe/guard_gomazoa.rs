// Generated from the card store by `just card header`: notes go below the end marker.
//! Guard Gomazoa {2}{U}
//! Creature — Jellyfish, 1/3
//!
//! Defender, flying
//! Prevent all combat damage that would be dealt to this creature.
// End of the generated card header.
// Provisional (unread 0b056e7f6e00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::GuardGomazoa
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
