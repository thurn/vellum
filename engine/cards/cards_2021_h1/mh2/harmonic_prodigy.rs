// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonic Prodigy {1}{R}
//! Creature — Human Wizard, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! If a triggered ability of a Shaman or another Wizard you control triggers, that ability triggers
//! an additional time.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// "A Shaman or another Wizard" is two rules that no permanent is under both of: "another" is
// said of the Wizards that aren't Shamans alone.
static SHAMANS_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            Filter::Subtype(Subtype::Shaman),
            yours(),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};
static OTHER_WIZARDS_TRIGGER_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[
            Filter::Subtype(Subtype::Wizard),
            Filter::Not(&Filter::Subtype(Subtype::Shaman)),
            yours(),
        ])),
        cause: TriggerCause::Any,
        spells: false,
        another: true,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::HarmonicProdigy
    .abilities(&[
        Ability::prowess(),
        Ability::rule_change(&SHAMANS_TRIGGER_AGAIN),
        Ability::rule_change(&OTHER_WIZARDS_TRIGGER_AGAIN),
    ])
    .card();
