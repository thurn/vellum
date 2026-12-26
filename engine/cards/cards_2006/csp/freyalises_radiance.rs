// Generated from the card store by `just card header`: notes go below the end marker.
//! Freyalise's Radiance {1}{G}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Snow permanents don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread be442b3a0676, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreyalisesRadiance
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(permanents(Filter::Supertypes(Supertypes::SNOW))),
            when: When::Never,
        }),
    ])
    .card();
