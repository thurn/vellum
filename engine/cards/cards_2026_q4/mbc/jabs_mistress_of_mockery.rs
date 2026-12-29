// Generated from the card store by `just card header`: notes go below the end marker.
//! Jabs, Mistress of Mockery {2}{R}
//! Legendary Creature — Human Rogue, 2/3
//!
//! If a triggered ability of a permanent you control but don't own triggers, that ability triggers
//! an additional time.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static STOLEN_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            yours(),
            Filter::Not(&Filter::OwnedByController),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::JabsMistressOfMockery
    .abilities(&[Ability::rule_change(&STOLEN_TRIGGER_AGAIN)])
    .card();
