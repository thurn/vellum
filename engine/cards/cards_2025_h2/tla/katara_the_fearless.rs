// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, the Fearless {G}{W}{U}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! If a triggered ability of an Ally you control triggers, that ability triggers an additional
//! time.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If a triggered ability of an Ally you control triggers, that ability triggers an additional
/// time."
static ALLIES_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            Filter::Subtype(Subtype::Ally),
            yours(),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::KataraTheFearless
    .abilities(&[Ability::rule_change(&ALLIES_TRIGGER_AGAIN)])
    .card();
