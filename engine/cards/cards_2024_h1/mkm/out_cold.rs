// Generated from the card store by `just card header`: notes go below the end marker.
//! Out Cold {3}{U}
//! Instant
//!
//! This spell can't be countered. (This includes by the ward ability.)
//! Tap up to two target creatures and put a stun counter on each of them. Investigate. (If a
//! permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::OutCold
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
                investigate(),
            ])),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
