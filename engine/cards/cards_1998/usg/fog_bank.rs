// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog Bank {1}{U}
//! Creature — Wall, 0/2
//!
//! Defender (This creature can't attack.)
//! Flying
//! Prevent all combat damage that would be dealt to and dealt by this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::FogBank
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(this())),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::This),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .in_paragraph_before(),
    ])
    .card();
