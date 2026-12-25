// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn Elemental {W}{W}{W}{W}
//! Creature — Elemental, 3/3
//!
//! Flying
//! Prevent all damage that would be dealt to this creature.
// End of the generated card header.
// Provisional (unread f29d1a86c788, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::DawnElemental
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
