// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfield Vocalist {3}{U}
//! Creature — Human Bard, 3/4
//!
//! If a permanent entering the battlefield causes a triggered ability of a permanent you control to
//! trigger, that ability triggers an additional time.
//! Warp {1}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If a permanent entering the battlefield causes a triggered ability of a permanent you control to
/// trigger, that ability triggers an additional time."
static ENTERING_TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(yours()),
        cause: TriggerCause::PermanentEntering(&Filter::Any),
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::StarfieldVocalist
    .abilities(&[Ability::rule_change(&ENTERING_TRIGGERS_AGAIN)])
    .casting(&[CastingOption::warp(mana("{1}{U}"))])
    .card();
