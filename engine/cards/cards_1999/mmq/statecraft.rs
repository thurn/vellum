// Generated from the card store by `just card header`: notes go below the end marker.
//! Statecraft {3}{U}
//! Enchantment
//!
//! Prevent all combat damage that would be dealt to and dealt by creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const YOURS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::Statecraft
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(permanents(YOURS))),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: YOURS,
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .in_paragraph_before(),
    ])
    .card();
