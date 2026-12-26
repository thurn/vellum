// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wanderer {3}{W}
//! Legendary Planeswalker, loyalty 5
//!
//! Prevent all noncombat damage that would be dealt to you and other permanents you control.
//! −2: Exile target creature with power 4 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TheWanderer
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Both(
                    Players::You,
                    Objects::Other(&permanents(Filter::Whose(&Players::You))),
                )),
                combat: Some(false),
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
            ))
            .effect(&exile(target())),
    ])
    .card();
