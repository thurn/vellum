// Generated from the card store by `just card header`: notes go below the end marker.
//! Hama Pashar, Ruin Seeker {1}{W}{U}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Room abilities of dungeons you own trigger an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HamaPasharRuinSeeker
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::DungeonRoomsYouOwn,
            cause: TriggerCause::Any,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])
    .card();
