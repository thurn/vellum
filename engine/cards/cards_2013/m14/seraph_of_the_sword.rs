// Generated from the card store by `just card header`: notes go below the end marker.
//! Seraph of the Sword {3}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Prevent all combat damage that would be dealt to this creature.
// End of the generated card header.
// Provisional (unread 939098bd3ca0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::SeraphOfTheSword
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
