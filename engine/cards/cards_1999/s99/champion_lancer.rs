// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion Lancer {4}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Prevent all damage that would be dealt to this creature by creatures.
// End of the generated card header.
// Provisional (unread 21d143dfa73a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ChampionLancer
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Types(Types::CREATURE),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
