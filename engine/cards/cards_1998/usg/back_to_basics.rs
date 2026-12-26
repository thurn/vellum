// Generated from the card store by `just card header`: notes go below the end marker.
//! Back to Basics {2}{U}
//! Enchantment
//!
//! Nonbasic lands don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread 70aec799f9cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackToBasics
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
        ]))),
        when: When::Never,
    })])
    .card();
