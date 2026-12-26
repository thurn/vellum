// Generated from the card store by `just card header`: notes go below the end marker.
//! Hushbringer {1}{W}
//! Creature — Faerie, 1/2
//!
//! Flying, lifelink
//! Creatures entering or dying don't cause abilities to trigger.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: Filter = Filter::Types(Types::CREATURE);

static ENTERING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::EnteringCausesNoTriggers(CREATURE),
    when: When::AsUsual,
};

static DYING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::DyingCausesNoTriggers(CREATURE),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Hushbringer
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&ENTERING),
        Ability::rule_change(&DYING).in_paragraph_before(),
    ])
    .card();
