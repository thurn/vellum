// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Bane of the Dead {3}{W/B}{W/B}{W/B}
//! Legendary Planeswalker — Kaya, loyalty 7
//!
//! Your opponents and permanents your opponents control with hexproof can be the targets of spells
//! and abilities you control as though they didn't have hexproof.
//! −3: Exile target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KayaBaneOfTheDead
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::IgnoreOpponentHexproof,
            when: When::AsUsual,
        }),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&exile(target())),
    ])
    .card();
