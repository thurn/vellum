// Generated from the card store by `just card header`: notes go below the end marker.
//! Argothian Treefolk {3}{G}{G}
//! Creature — Treefolk, 3/5
//!
//! Prevent all damage that would be dealt to this creature by artifact sources.
// End of the generated card header.
// Provisional (unread 9a56fb5ba9e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::ArgothianTreefolk
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Types(Types::ARTIFACT),
            to: Some(Recipients::Permanents(Objects::This)),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
