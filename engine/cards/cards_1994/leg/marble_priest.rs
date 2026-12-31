// Generated from the card store by `just card header`: notes go below the end marker.
//! Marble Priest {5}
//! Artifact Creature — Cleric, 3/3
//!
//! All Walls able to block this creature do so.
//! Prevent all combat damage that would be dealt to this creature by Walls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::MarblePriest
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlockBy {
                attackers: this(),
                blockers: &Filter::Subtype(Subtype::Wall),
            },
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Subtype(Subtype::Wall),
                to: Some(Recipients::Permanents(Objects::This)),
                combat: Some(true),
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
