// Generated from the card store by `just card header`: notes go below the end marker.
//! Nessian Boar {3}{G}{G}
//! Creature — Boar, 10/6
//!
//! All creatures able to block this creature do so.
//! Whenever this creature becomes blocked by a creature, that creature's controller draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NessianBoar
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(
            &const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
        )
        .effect(&draw(controller_of(Objects::TriggeredOn), 1)),
    ])
    .card();
