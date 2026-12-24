// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoes of Eternity {3}{C}{C}{C}
//! Kindred Enchantment — Eldrazi
//!
//! If a triggered ability of a colorless spell you control or another colorless permanent you
//! control triggers, that ability triggers an additional time.
//! Whenever you cast a colorless spell, copy it. You may choose new targets for the copy. (A copy
//! of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If a triggered ability of a colorless spell you control or another colorless permanent you
/// control triggers, that ability triggers an additional time."
static TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(Filter::All(&[Filter::Colorless, yours()])),
        cause: TriggerCause::Any,
        spells: true,
        another: true,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::EchoesOfEternity
    .abilities(&[
        Ability::rule_change(&TRIGGERS_AGAIN),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
