// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Marit Lage {3}{R}{R}
//! Enchantment
//!
//! When this enchantment enters, tap all Islands.
//! Islands don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread 32c91fe37b35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfMaritLage
    .abilities(&[
        when_enters(&Effect::Tap(permanents(Filter::Subtype(Subtype::Island)))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Subtype(Subtype::Island))),
            when: When::Never,
        }),
    ])
    .card();
