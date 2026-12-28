// Generated from the card store by `just card header`: notes go below the end marker.
//! Indentured Oaf {3}{R}
//! Creature — Ogre Warrior, 4/3
//!
//! Prevent all damage that this creature would deal to red creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::IndenturedOaf
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::OneOf(&Objects::This),
            to: Some(Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::RED),
            ])))),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
