// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud, Midgar Mercenary {W}{W}
//! Legendary Creature — Human Soldier Mercenary, 2/1
//!
//! When Cloud enters, search your library for an Equipment card, reveal it, put it into your hand,
//! then shuffle.
//! As long as Cloud is equipped, if a triggered ability of Cloud or an Equipment attached to it
//! triggers, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);

/// "If a triggered ability of Cloud or an Equipment attached to it triggers, that ability triggers
/// an additional time."
static TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::ThisOrAttached(&EQUIPMENT),
        cause: TriggerCause::Any,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CloudMidgarMercenary
    .abilities(&[
        when_enters(&search(you(), EQUIPMENT, Found::RevealToHand)),
        Ability::rule_change(&TRIGGERS_AGAIN)
            .only_if(&Condition::Is(Objects::This, Filter::Equipped)),
    ])
    .card();
