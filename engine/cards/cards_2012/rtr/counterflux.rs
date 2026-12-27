// Generated from the card store by `just card header`: notes go below the end marker.
//! Counterflux {U}{U}{R}
//! Instant
//!
//! This spell can't be countered.
//! Counter target spell you don't control.
//! Overload {1}{U}{U}{R} (You may cast this spell for its overload cost. If you do, change "target"
//! in its text to "each.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::CastingOption;

use crate::prelude::*;

const FILTER: Filter = Filter::Not(&Filter::Whose(&Players::You));

pub static CARD: CardDef = Printed::Counterflux
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, FILTER))
            .effect(&counter(target())),
        Ability::spell().effect(&Effect::Counter(Objects::All {
            zone: Zone::Stack,
            filter: FILTER,
        })),
    ])
    .casting(&[CastingOption::overload(mana("{1}{U}{U}{R}"), 2)])
    .card();
