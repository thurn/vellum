// Generated from the card store by `just card header`: notes go below the end marker.
//! Bothersome Quasit {2}{R}
//! Creature — Demon, 3/2
//!
//! Menace
//! Goaded creatures your opponents control can't block.
//! Whenever you cast a noncreature spell, goad target creature an opponent controls. (Until your
//! next turn, that creature attacks each combat if able and attacks a player other than you if
//! able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Goaded creatures your opponents control."
const HECKLED: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Goaded,
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::BothersomeQuasit
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(HECKLED),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&goad(target())),
    ])
    .card();
