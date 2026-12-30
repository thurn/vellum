// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Summoning {G}
//! Instant
//!
//! This spell can't be countered.
//! The next creature spell you cast this turn can be cast as though it had flash. That spell can't
//! be countered. That creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SavageSummoning
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
                    when: When::AsInstant,
                },
                cant_be_countered: true,
                enters_with: Some(CounterKind::PlusOne),
            }),
        ))),
    ])
    .card();
