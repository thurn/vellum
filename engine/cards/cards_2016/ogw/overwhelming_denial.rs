// Generated from the card store by `just card header`: notes go below the end marker.
//! Overwhelming Denial {2}{U}{U}
//! Instant
//!
//! Surge {U}{U} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! This spell can't be countered.
//! Counter target spell.
// End of the generated card header.
// Provisional (unread 8b996dfe74ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverwhelmingDenial
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{U}{U}"))])
    .card();
