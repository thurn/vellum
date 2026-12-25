// Generated from the card store by `just card header`: notes go below the end marker.
//! Emmara Tandris {5}{G}{W}
//! Legendary Creature — Elf Shaman, 5/7
//!
//! Prevent all damage that would be dealt to creature tokens you control.
// End of the generated card header.
// Provisional (unread 2a0528c353cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::EmmaraTandris
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])))),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
