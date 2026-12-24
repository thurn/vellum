// Generated from the card store by `just card header`: notes go below the end marker.
//! Tresserhorn Skyknight {5}{B}{B}
//! Creature — Zombie Knight, 5/3
//!
//! Flying
//! Prevent all damage that would be dealt to this creature by creatures with first strike.
// End of the generated card header.
// Provisional (unread aa8350aba5a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TresserhornSkyknight
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FIRST_STRIKE),
            ]),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
