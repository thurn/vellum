// Generated from the card store by `just card header`: notes go below the end marker.
//! Wulfgar of Icewind Dale {3}{R}{G}
//! Legendary Creature — Human Barbarian, 4/4
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! If a creature you control attacking causes a triggered ability of a permanent you control to
//! trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WulfgarOfIcewindDale
    .abilities(&[
        Ability::MELEE,
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(Filter::Whose(&Players::You)),
                cause: TriggerCause::ControlledCreatureAttacking,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
