// Generated from the card store by `just card header`: notes go below the end marker.
//! Dolmen Gate {2}
//! Artifact
//!
//! Prevent all combat damage that would be dealt to attacking creatures you control.
// End of the generated card header.
// Provisional (unread d7740da458f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::DolmenGate
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])))),
            combat: Some(true),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
