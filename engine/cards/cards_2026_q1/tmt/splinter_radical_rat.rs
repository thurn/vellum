// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter, Radical Rat {1}{W/B}{W/B}
//! Legendary Creature — Mutant Ninja Rat, 2/4
//!
//! If a triggered ability of a Ninja creature you control triggers, that ability triggers an
//! additional time.
//! {1}{U}: Target Ninja can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 74f26ae11eec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SplinterRadicalRat
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Ninja),
                ])),
                cause: TriggerCause::Any,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Ninja),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
